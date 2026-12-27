//! A qué hora, en qué sesión y a nombre de quién queda una venta que llega tarde (spec 014, CA-1, CA-2
//! y CA-7). Las tablas son las de `contrato/valores.md`, con las horas contadas hacia atrás desde ahora.
//!
//! El servidor cuenta desde que le llega el pedido, un poco después de que la prueba lo arma. Por eso
//! un borde que se cruza hacia adelante se prueba con [`HOLGURA`] de menos; al milisegundo lo prueba
//! `dominio`, que no usa reloj.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use axum::Router;
use comun::*;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

const VENDEDOR: &str = "900480319";
const OTRA_BODEGA: &str = "0b0de6a0-0000-4000-8000-00000000000b";
const OTRO_CELULAR: &str = "900480318";
const NADA: [&str; 0] = [];

const SEGUNDO: i64 = 1_000;
const HORA: i64 = 60 * MINUTO;
/// Lo que puede demorar una máquina muy cargada entre armar un pedido y recibirlo.
const HOLGURA: i64 = 30 * SEGUNDO;

/// La sesión `n` de esa persona, desde esa hora, en ese celular.
async fn sesion(prueba: &Prueba, n: u32, celular: &str, en: u32, entro: i64) -> String {
    let abierta = Abierta {
        n,
        celular,
        aparato: en,
        modelo: None,
        entro,
        usado: reloj(),
    };
    prueba.abrir(&abierta).await
}

/// Una bodega de hace 90 días, con su dueño, un vendedor, y leche que se contó al empezar.
async fn bodega(prueba: &Prueba) -> Router {
    prueba.cuenta(BODEGA, CELULAR).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    prueba.desde_hace(BODEGA, "90 days").await;
    prueba
        .producto(BODEGA, &id(1), "7751271021975", "Leche", "unidad", 450)
        .await;
    prueba
        .mover(BODEGA, &id(1), "correccion", "conteo", 1_000)
        .await;
    prueba.cliente(BODEGA, 1, "Clienta inventada", None).await;
    prueba.anotado_a_las(reloj() - 89 * DIA).await;
    prueba.servidor(CLAVE)
}

fn una_leche() -> Value {
    venta(&[linea(1, 1, 450)], yape(), 450)
}

// --- CA-1 ---

/// Cuál de las horas queda: la del celular tal cual, el inicio de la sesión, o esa.
enum Queda {
    LaDelCelular,
    ElInicio,
    /// Contada por el servidor.
    Esa(i64),
}

/// La tabla «Qué hora vale», fila por fila. Cada una, en su celular y en su sesión: la bodega existe
/// desde mucho antes, así que el límite solo puede ser la sesión.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_la_tabla_que_hora_vale(_: PgPoolOptions, conexion: PgConnectOptions) {
    const DOS_ANOS: i64 = 730 * DIA;
    let prueba = Prueba::nueva(conexion);
    let app = bodega(&prueba).await;
    // Entró a las 8:00 y la venta llega a las 10:52, menos en las dos de recién entrado.
    let desde_las_8 = 172 * MINUTO;
    // Cuánto hace que entró; la venta y el envío según el celular, desde ahora; cuál queda y su marca.
    for (v, (que, entro, al_vender, al_enviar, queda, marcada)) in (1..).zip([
        (
            "bien",
            desde_las_8,
            -10 * MINUTO,
            0,
            Queda::LaDelCelular,
            false,
        ),
        (
            "4 minutos atrasado",
            desde_las_8,
            -14 * MINUTO,
            -4 * MINUTO,
            Queda::LaDelCelular,
            false,
        ),
        (
            "3 minutos atrasado, recién entró",
            3 * MINUTO,
            -5 * MINUTO,
            -3 * MINUTO,
            Queda::ElInicio,
            false,
        ),
        (
            "40 segundos atrasado, y se corrige antes de enviar",
            30 * SEGUNDO,
            -MINUTO,
            0,
            Queda::ElInicio,
            false,
        ),
        (
            "adelantado 2 años",
            desde_las_8,
            DOS_ANOS - 10 * MINUTO,
            DOS_ANOS,
            Queda::Esa(-10 * MINUTO),
            true,
        ),
        (
            "corregido entre los dos",
            desde_las_8,
            DOS_ANOS,
            0,
            Queda::Esa(0),
            true,
        ),
        (
            "prendido en 1970 y corregido después",
            desde_las_8,
            i64::MIN,
            0,
            Queda::ElInicio,
            true,
        ),
    ]) {
        let ya = reloj();
        let inicio = ya - entro;
        let token = sesion(&prueba, v, CELULAR, v, inicio).await;
        let hora = (ya + al_vender.max(-ya)).max(0);
        let cuerpo = con(con(una_leche(), "hora", hora), "reloj", ya + al_enviar);
        vender(&app, &token, v, cuerpo.clone()).await.json(201);
        let quedo = prueba.quedo(v).await.unwrap();
        match queda {
            Queda::LaDelCelular => assert_eq!(quedo.hora, hora, "{que}"),
            Queda::ElInicio => assert_eq!(quedo.hora, inicio, "{que}"),
            Queda::Esa(desde_ahora) => cerca(quedo.hora, ya + desde_ahora, ya, que),
        }
        // La original se guarda siempre.
        assert_eq!(
            (quedo.hora_celular, quedo.reloj_celular),
            (hora, ya + al_enviar),
            "{que}"
        );
        let marcas = if marcada {
            &["hora_corregida"][..]
        } else {
            &NADA
        };
        assert_eq!(quedo.marcas, marcas, "{que}");
        assert_eq!(quedo.cierre, None, "{que}");
        // Repetirla no vuelve a calcular nada.
        let otra_vez = con(cuerpo, "reloj", ya + al_enviar + MINUTO);
        vender(&app, &token, v, otra_vez).await.json(200);
        assert_eq!(prueba.quedo(v).await.unwrap(), quedo, "{que}");
    }
}

/// En un fiado, la cuenta del cliente lleva la misma hora que la venta: la de la sesión, no la de 1970.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_la_cuenta_del_cliente_lleva_esa_hora(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = bodega(&prueba).await;
    let inicio = reloj() - 3 * HORA;
    let token = sesion(&prueba, 1, CELULAR, 1, inicio).await;
    let de_1970 = hecha_a_las(venta(&[otro_monto(300)], fiado(1), 300), 60_000);
    let r = vender(&app, &token, 1, de_1970).await.json(201);
    assert_eq!(r["cliente"]["ultima_vez"], inicio);
    let cuenta = ver_cuenta(&app, &token, 1, None).await.json(200);
    assert_eq!(cuenta["movimientos"][0]["hora"], inicio);
}

// --- CA-2 ---

/// Cuándo se hizo la venta desde el cierre, si queda marcada al enviarla quien ya probó que es él, y si
/// queda marcada cuando le quitaron el acceso. `None`: no entra.
const TRAS_UN_CIERRE: [(&str, i64, Option<[bool; 2]>); 6] = [
    ("una hora antes", -HORA, Some([false, true])),
    ("a los 5 minutos", 5 * MINUTO - HOLGURA, Some([false, true])),
    (
        "a los 5 minutos y un segundo",
        5 * MINUTO + SEGUNDO,
        Some([true, true]),
    ),
    ("al día siguiente", 16 * HORA, Some([true, true])),
    ("a los 3 días", 3 * DIA - HOLGURA, Some([true, true])),
    ("a los 3 días y un segundo", 3 * DIA + SEGUNDO, None),
];

/// La tabla «Tras un cierre» con cada motivo, fila por fila. La envía el token cerrado y, en otro
/// celular igual, una sesión nueva de la misma persona. Con 422 no se guarda nada.
///
/// Con el PIN cambiado el token cerrado no entrega (CA-6): ahí solo vale la sesión nueva.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_la_tabla_tras_un_cierre(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = bodega(&prueba).await;
    let (mut v, mut n) = (0, 0);
    for motivo in CIERRES {
        for con_nueva in [false, true] {
            if motivo == "pin_cambiado" && !con_nueva {
                continue;
            }
            // Se cerró hace 5 días. La nueva es de hace una hora: después de todo lo que se vendió.
            let ya = reloj();
            let cierre = ya - 5 * DIA;
            n += 2;
            let cerrado = sesion(&prueba, n, VENDEDOR, n, cierre - 20 * DIA).await;
            prueba.cerrada(n, motivo, cierre).await;
            let token = if con_nueva {
                sesion(&prueba, n + 1, VENDEDOR, n, ya - HORA).await
            } else {
                cerrado
            };
            let apartado = !con_nueva && ["cerrado_por_el_dueno", "retirado"].contains(&motivo);
            for (cuando, desde_el_cierre, entra) in TRAS_UN_CIERRE {
                let caso = format!("{motivo}, con sesión nueva: {con_nueva}, {cuando}");
                v += 1;
                let hora = cierre + desde_el_cierre;
                let armada = reloj();
                let cuerpo = hecha_a_las(una_leche(), hora);
                let Some(marcada) = entra else {
                    let antes = prueba.foto(None).await;
                    let r = vender(&app, &token, v, cuerpo).await;
                    assert_eq!(r.par(), FUERA_DE_PLAZO, "{caso}");
                    assert_eq!(prueba.foto(None).await, antes, "{caso}");
                    continue;
                };
                let r = vender(&app, &token, v, cuerpo).await;
                assert_eq!(r.estado, 201, "{caso}: {}", r.texto);
                let marcada = marcada[usize::from(apartado)];
                let marcas = if marcada {
                    &["tras_un_cierre"][..]
                } else {
                    &NADA
                };
                let quedo = prueba.quedo(v).await.unwrap();
                // Más de 5 minutos después del cierre queda con la hora que cuenta el servidor.
                let calculada = desde_el_cierre > 5 * MINUTO;
                if calculada {
                    cerca(quedo.hora, hora, armada, &caso);
                }
                let esperado = Quedo {
                    hora: if calculada { quedo.hora } else { hora },
                    marcas: marcas.iter().map(|m| (*m).to_owned()).collect(),
                    cierre: marcada.then_some(cierre),
                    persona: VENDEDOR.to_owned(),
                    hora_celular: hora,
                    reloj_celular: quedo.reloj_celular,
                };
                assert_eq!(quedo, esperado, "{caso}");
            }
        }
    }
    assert_eq!(v, 9 * 6);
}

/// El plazo es para hacer la venta, no para que llegue: una de antes del cierre entra dos semanas
/// después, y repetir una que ya entró da 200 aunque su hora calculada ya esté fuera de plazo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_el_plazo_es_para_hacerla(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = bodega(&prueba).await;
    let cierre = reloj() - 14 * DIA;
    let token = sesion(&prueba, 1, CELULAR, 1, cierre - 20 * DIA).await;
    prueba.cerrada(1, "salir", cierre).await;
    let hora = cierre - HORA;
    let cuerpo = hecha_a_las(una_leche(), hora);
    entregada(&vender(&app, &token, 1, cuerpo.clone()).await, 201, 1, 450);
    let quedo = prueba.quedo(1).await.unwrap();
    assert_eq!((quedo.hora, quedo.cierre), (hora, None));
    assert_eq!(quedo.marcas, NADA);

    // El celular se atrasó entre los dos envíos: según sus horas, se acaba de hacer.
    let antes = prueba.foto(None).await;
    let fuera = con(cuerpo.clone(), "reloj", hora);
    entregada(&vender(&app, &token, 1, fuera.clone()).await, 200, 1, 450);
    // Y con otros datos sigue siendo la que ya estaba.
    let otra = con(fuera.clone(), "total", 1);
    let r = vender(&app, &token, 1, otra).await;
    assert_eq!(r.par(), VENTA_YA_GUARDADA);
    // La misma, con un identificador nuevo, ya no entra.
    let r = vender(&app, &token, 2, fuera).await;
    assert_eq!(r.par(), FUERA_DE_PLAZO);
    assert_eq!(prueba.foto(None).await, antes);
}

/// Un celular adelantado que corrige su hora antes de enviar (`reloj` menor que `hora`), a los 5 días del
/// cierre: no se sabe cuándo vendió, así que entra a la hora en que llega y marcada como hecha tras el
/// cierre. Con las dos horas iguales el plazo sigue: 422, y no se guarda nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_con_la_hora_corregida_antes_de_enviar_no_hay_plazo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let app = bodega(&prueba).await;
    let ya = reloj();
    let cierre = ya - 5 * DIA;
    for (n, motivo) in (1..).zip(["salir", "cerrado_por_el_dueno"]) {
        let token = sesion(&prueba, n, VENDEDOR, n, cierre - 20 * DIA).await;
        prueba.cerrada(n, motivo, cierre).await;
        let adelantado = ya + 730 * DIA;
        let una = |reloj: i64| con(con(una_leche(), "hora", adelantado), "reloj", reloj);

        let antes = prueba.foto(None).await;
        let r = vender(&app, &token, n, una(adelantado)).await;
        assert_eq!(r.par(), FUERA_DE_PLAZO, "{motivo}");
        assert_eq!(prueba.foto(None).await, antes, "{motivo}");

        // Basta un milisegundo menos.
        for (v, al_enviar) in [(n * 10, ya), (n * 10 + 1, adelantado - 1)] {
            let caso = format!("{motivo}, venta {v}");
            let armada = reloj();
            let r = vender(&app, &token, v, una(al_enviar)).await;
            assert_eq!(r.estado, 201, "{caso}: {}", r.texto);
            let quedo = prueba.quedo(v).await.unwrap();
            cerca(quedo.hora, armada, armada, &caso);
            assert_eq!(quedo.marcas, ["hora_corregida", "tras_un_cierre"], "{caso}");
            assert_eq!(quedo.cierre, Some(cierre), "{caso}");
            assert_eq!(quedo.persona, VENDEDOR, "{caso}");
            assert_eq!(
                (quedo.hora_celular, quedo.reloj_celular),
                (adelantado, al_enviar),
                "{caso}"
            );
        }
    }
}

/// El orden: 400, 401, 422 por la forma, ya guardada, fuera de plazo, y recién entonces lo que no existe.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_en_que_orden_se_rechaza(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = bodega(&prueba).await;
    let cierre = reloj() - 5 * DIA;
    let token = sesion(&prueba, 1, CELULAR, 1, cierre - DIA).await;
    prueba.cerrada(1, "otro_celular", cierre).await;
    let antes = prueba.foto(None).await;
    let tarde = |cuerpo: Value| hecha_a_las(cuerpo, cierre + 4 * DIA);
    let a_tiempo = |cuerpo: Value| hecha_a_las(cuerpo, cierre - HORA);
    let sin_producto = venta(&[linea(99, 1, 450)], yape(), 450);
    let sin_cliente = venta(&[otro_monto(300)], fiado(99), 300);
    let mal_hecha = venta(&[linea(1, 0, 450)], yape(), 0);
    let inventado = "f".repeat(64);
    for (que, token, cuerpo, esperado) in [
        (
            "no se entiende",
            &inventado,
            con(una_leche(), "costo", 1),
            PEDIDO_INVALIDO,
        ),
        (
            "sin sesión",
            &inventado,
            tarde(mal_hecha.clone()),
            SESION_CERRADA,
        ),
        ("mal hecha", &token, tarde(mal_hecha), VENTA_INVALIDA),
        (
            "tarde, sin producto",
            &token,
            tarde(sin_producto.clone()),
            FUERA_DE_PLAZO,
        ),
        (
            "tarde, sin cliente",
            &token,
            tarde(sin_cliente.clone()),
            FUERA_DE_PLAZO,
        ),
        (
            "sin producto",
            &token,
            a_tiempo(sin_producto),
            PRODUCTO_NO_EXISTE,
        ),
        (
            "sin cliente",
            &token,
            a_tiempo(sin_cliente),
            CLIENTE_NO_EXISTE,
        ),
    ] {
        let r = vender(&app, token, 1, cuerpo).await;
        assert_eq!(r.par(), esperado, "{que}");
    }
    assert_eq!(prueba.foto(None).await, antes);
}

/// Con la sesión abierta no hay plazo: 10 días sin conexión no marcan ni rechazan nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_con_la_sesion_abierta_no_hay_plazo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = bodega(&prueba).await;
    let ya = reloj();
    let token = sesion(&prueba, 1, CELULAR, 1, ya - 20 * DIA).await;
    let hora = ya - 10 * DIA;
    let r = vender(&app, &token, 1, hecha_a_las(una_leche(), hora)).await;
    assert_eq!(r.json(201)["productos"][0]["stock"], 999);
    let quedo = prueba.quedo(1).await.unwrap();
    assert_eq!((quedo.hora, quedo.cierre), (hora, None));
    assert_eq!(quedo.marcas, NADA);
}

// --- CA-7 ---

/// Entra el dueño en el celular del vendedor: lo de antes queda a nombre de quien lo vendió, con su
/// hora; lo hecho entre el cierre y el ingreso, igual y marcado; y lo de después, al dueño. También en el
/// libro de stock y en la cuenta del cliente.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_lo_de_antes_es_de_quien_lo_vendio(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = bodega(&prueba).await;
    let ya = reloj();
    let cierre = ya - 2 * DIA;
    sesion(&prueba, 1, VENDEDOR, 2, ya - 10 * DIA).await;
    prueba.cerrada(1, "otro_celular", cierre).await;
    let token = sesion(&prueba, 2, CELULAR, 2, ya - HORA).await;
    let al_empezar = [prueba.libro().await.len(), 0];
    for (v, hora, persona, marcada) in [
        (1, ya - 3 * DIA, VENDEDOR, false),
        (2, ya - DIA, VENDEDOR, true),
        (3, ya - HORA / 2, CELULAR, false),
    ] {
        let una = venta(&[linea(1, 1, 450)], fiado(1), 450);
        let armada = reloj();
        let r = vender(&app, &token, v, hecha_a_las(una, hora)).await;
        // La sesión que envía está abierta: recibe lo de siempre.
        let r = r.json(201);
        assert_eq!(r["productos"][0]["stock"], 1_000 - i64::from(v));
        assert_eq!(r["cliente"]["deuda"], 450 * i64::from(v));
        let quedo = prueba.quedo(v).await.unwrap();
        // La marcada, con la hora que cuenta el servidor.
        if marcada {
            cerca(quedo.hora, hora, armada, &v.to_string());
        } else {
            assert_eq!(quedo.hora, hora, "{v}");
        }
        assert_eq!(quedo.persona, persona, "{v}");
        assert_eq!(quedo.cierre, marcada.then_some(cierre), "{v}");
        assert_eq!(quedo.marcas.len(), usize::from(marcada), "{v}");
        // `quién` va al final en los dos.
        let del_stock = prueba.libro().await.split_off(al_empezar[0]);
        let de_la_cuenta = prueba.cuentas_de_clientes().await;
        for fila in [del_stock.last(), de_la_cuenta.last()] {
            let fila = fila.unwrap();
            assert!(fila.ends_with(persona), "{v}: {fila}");
        }
    }
}

/// Las dos filas de la tabla «De qué sesión es una venta»: un ingreso que llegó tarde y se cerró solo a
/// los 3 segundos no le quita sus ventas a la sesión que seguía abierta, ni les cuenta el plazo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_un_ingreso_descartado_no_cuenta(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = bodega(&prueba).await;
    let ya = reloj();
    let cierre = ya - DIA;
    let entro = cierre - 20 * DIA;
    sesion(&prueba, 1, VENDEDOR, 2, entro).await;
    prueba.cerrada(1, "salir", cierre).await;
    sesion(&prueba, 2, CELULAR, 2, entro + 3 * SEGUNDO).await;
    prueba.cerrada(2, "salir", entro + 6 * SEGUNDO).await;
    let nueva = sesion(&prueba, 3, CELULAR, 2, ya - HORA).await;
    for (v, hora, marcada) in [(1, cierre - 3 * HORA, false), (2, cierre + HORA / 2, true)] {
        let armada = reloj();
        let r = vender(&app, &nueva, v, hecha_a_las(una_leche(), hora)).await;
        assert_eq!(r.estado, 201, "{v}: {}", r.texto);
        let quedo = prueba.quedo(v).await.unwrap();
        // La marcada, con la hora que cuenta el servidor.
        if marcada {
            cerca(quedo.hora, hora, armada, &v.to_string());
        } else {
            assert_eq!(quedo.hora, hora, "{v}");
        }
        assert_eq!(quedo.persona, VENDEDOR, "{v}");
        assert_eq!(quedo.cierre, marcada.then_some(cierre), "{v}");
    }
}

/// De varias sesiones del mismo celular: la que a esa hora seguía abierta y, si eran dos, la última en
/// empezar. Si ninguna, la última en cerrarse, aunque otra haya empezado después.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_cual_de_varias_sesiones(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = bodega(&prueba).await;
    let ya = reloj();
    // La del vendedor empezó antes y se cerró después que la del dueño.
    let (del_vendedor, del_dueno) = (ya - 3 * DIA, ya - 5 * DIA);
    sesion(&prueba, 1, VENDEDOR, 2, ya - 20 * DIA).await;
    prueba.cerrada(1, "otro_celular", del_vendedor).await;
    sesion(&prueba, 2, CELULAR, 2, ya - 10 * DIA).await;
    prueba.cerrada(2, "salir", del_dueno).await;
    let nueva = sesion(&prueba, 3, CELULAR, 2, ya - HORA).await;
    for (v, que, hora, persona, cierre) in [
        (
            1,
            "solo estaba la del vendedor",
            ya - 15 * DIA,
            VENDEDOR,
            None,
        ),
        (
            2,
            "las dos: la última en empezar",
            ya - 7 * DIA,
            CELULAR,
            None,
        ),
        (3, "la del dueño ya se cerró", ya - 4 * DIA, VENDEDOR, None),
        (
            4,
            "ninguna: la última en cerrarse",
            ya - 2 * DIA,
            VENDEDOR,
            Some(del_vendedor),
        ),
        (5, "la que envía", ya - HORA / 2, CELULAR, None),
    ] {
        let armada = reloj();
        let r = vender(&app, &nueva, v, hecha_a_las(una_leche(), hora)).await;
        assert_eq!(r.estado, 201, "{que}: {}", r.texto);
        let quedo = prueba.quedo(v).await.unwrap();
        // La marcada, con la hora que cuenta el servidor.
        if cierre.is_some() {
            cerca(quedo.hora, hora, armada, que);
        } else {
            assert_eq!(quedo.hora, hora, "{que}");
        }
        assert_eq!(quedo.persona, persona, "{que}");
        assert_eq!(quedo.cierre, cierre, "{que}");
    }
}

/// No cuenta la sesión de otro celular, ni la que tiene ese mismo celular en otra bodega: sin ninguna
/// suya de antes, la venta es de la sesión que la envía y desde que esa empezó.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_no_cuenta_otro_celular_ni_otra_bodega(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = bodega(&prueba).await;
    prueba.cuenta(OTRA_BODEGA, OTRO_CELULAR).await;
    let ya = reloj();
    let inicio = ya - HORA;
    // A esa hora estaban abiertas las dos.
    sesion(&prueba, 1, VENDEDOR, 3, ya - 20 * DIA).await;
    sesion(&prueba, 2, OTRO_CELULAR, 2, ya - 20 * DIA).await;
    let envia = sesion(&prueba, 3, CELULAR, 2, inicio).await;
    let hora = ya - 2 * DIA;
    let r = vender(&app, &envia, 1, hecha_a_las(una_leche(), hora)).await;
    r.json(201);
    let quedo = prueba.quedo(1).await.unwrap();
    assert_eq!((quedo.hora, &*quedo.persona), (inicio, CELULAR));
    assert_eq!((quedo.hora_celular, quedo.cierre), (hora, None));
    assert_eq!(quedo.marcas, ["hora_corregida"]);
    let ajenas = format!("SELECT count(*)::text FROM ventas WHERE bodega_id = '{OTRA_BODEGA}'");
    assert_eq!(prueba.filas(&ajenas).await, ["0"]);
}

/// Por las rutas, sin poner nada a mano: el vendedor sale, entra el dueño en ese celular y después lo
/// cierra otro. Lo del vendedor queda a su nombre.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_salir_y_entrar_por_las_rutas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let app = bodega(&prueba).await;
    let ya = reloj();
    let suyo = sesion(&prueba, 1, VENDEDOR, 2, ya - 10 * DIA).await;
    let sin_enviar = hecha_a_las(una_leche(), ya - DIA);
    assert_eq!(salir(&app, &suyo).await.estado, 204);
    let nuevo = entrar(&app, CELULAR, 2, json!({})).await.token(201);
    vender(&app, &nuevo, 1, sin_enviar.clone()).await.json(201);
    let quedo = prueba.quedo(1).await.unwrap();
    assert_eq!((quedo.hora, &*quedo.persona), (ya - DIA, VENDEDOR));
    assert_eq!(quedo.marcas, NADA);
    // Con el token de antes ya estaba.
    entregada(&vender(&app, &suyo, 1, sin_enviar).await, 200, 1, 450);
}
