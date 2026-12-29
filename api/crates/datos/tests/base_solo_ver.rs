//! Spec 022: el plan que lee el dueño, lo que no se guarda en «Solo ver» y las ventas que llegan, contra
//! PostgreSQL (CA-1, CA-5, CA-7 y CA-9). Las tablas son las de `contrato/valores.md`, con las horas
//! escritas a mano: en las de las ventas van contadas desde ahora, porque cuándo llegan lo pone la base.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::clientes::{
    CARMEN, Escrito, LUCIA, fiada, fiado, intentar_corregir_cliente, intentar_crear,
};
use comun::hechas::{dia, intentar_anular, ver};
use comun::pagos::{intentar_anular_pago, intentar_pagar, pago};
use comun::productos::{LECHE, PAN, PINA, Pedido, intentar};
use comun::resumen::{escrito, numero_de};
use comun::stock::{Cuenta, Llego, intentar_corregir, intentar_recibir};
use comun::ventas::{
    Cuando, DIA, DeVenta, MINUTO, YAPE, ahora, intentar_vender, otro, vender, vendida, venta,
};
use comun::{A, B, Prueba, QUIEN_A, QUIEN_B, preparar};
use datos::{
    Base, Error, GastoNuevo, LineaVendida, Motivo, PorQue, Suscripcion, Vendido, es_solo_ver,
};
use dominio::Dinero;
use dominio::celulares::Plan::{Basico, Negocio};
use dominio::gasto::Concepto;
use dominio::horas::Momento;
use dominio::suscripcion::Plazo;
use dominio::suscripcion::Situacion::{self, Activa, Gracia, Prueba as DePrueba, SoloVer};
use dominio::ventas::Medio;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use uuid::Uuid;

const HORA: i64 = 60 * MINUTO;
const SEGUNDO: i64 = 1000;
const DOS_ANIOS: i64 = 730 * DIA;

/// Lo que ve el dueño, y si está en «Solo ver»: al leer y con el candado tomado.
async fn plan_de(base: &Base, bodega: Uuid) -> (Suscripcion, [bool; 2]) {
    let mut lectura = base.leer(bodega).await.unwrap();
    let suscripcion = lectura.suscripcion().await.unwrap();
    let al_leer = lectura.esta_en_solo_ver().await.unwrap();
    drop(lectura);
    let escritura = base.escribir(bodega).await.unwrap();
    (suscripcion, [al_leer, escritura.esta_en_solo_ver()])
}

/// El plan se movió a esa hora de Lima.
async fn movido_el(prueba: &Prueba, bodega: Uuid, en_lima: &str) {
    prueba
        .sql(&format!(
            "UPDATE bodegas SET suscripcion_en = '{en_lima}-05' WHERE id = '{bodega}'"
        ))
        .await;
}

// --- CA-1: lo que ve el dueño ---

/// «`MiSuscripcion`», fila por fila, un segundo antes de la medianoche de Lima y en ella.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_el_plan_fila_por_fila_a_las_23_59_59_y_a_las_00_00_00(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    prueba.sembrar_administradores().await;
    // Las dos se registraron el 2026-12-22. B pagó hasta el 2027-02-28.
    for bodega in [A, B] {
        prueba.prueba_hasta(bodega, numero_de("2027-01-07")).await;
        movido_el(&prueba, bodega, "2026-12-22 10:00:00").await;
    }
    prueba
        .sembrar_pago_hasta(B, 0xC1, "basico", numero_de("2027-03-01"))
        .await;
    movido_el(&prueba, B, "2027-01-04 10:00:00").await;
    let reloj = prueba.con_reloj().await;
    for (bodega, ahora, estado, vende_hasta, quedan) in [
        (A, "2027-01-01 00:00:00", DePrueba, "2027-01-11", Some(5)),
        (A, "2027-01-01 23:59:59", DePrueba, "2027-01-11", Some(5)),
        (A, "2027-01-06 00:00:00", DePrueba, "2027-01-11", Some(0)),
        (A, "2027-01-06 23:59:59", DePrueba, "2027-01-11", Some(0)),
        (A, "2027-01-07 00:00:00", Gracia, "2027-01-11", None),
        (A, "2027-01-11 00:00:00", Gracia, "2027-01-11", None),
        (A, "2027-01-11 23:59:59", Gracia, "2027-01-11", None),
        (A, "2027-01-12 00:00:00", SoloVer, "2027-01-11", None),
        (A, "2028-01-12 12:00:00", SoloVer, "2027-01-11", None),
        (B, "2027-01-12 00:00:00", Activa, "2027-03-05", Some(47)),
        (B, "2027-02-25 00:00:00", Activa, "2027-03-05", Some(3)),
        (B, "2027-02-25 23:59:59", Activa, "2027-03-05", Some(3)),
        (B, "2027-02-28 23:59:59", Activa, "2027-03-05", Some(0)),
        (B, "2027-03-01 00:00:00", Gracia, "2027-03-05", None),
        (B, "2027-03-05 23:59:59", Gracia, "2027-03-05", None),
        (B, "2027-03-06 00:00:00", SoloVer, "2027-03-05", None),
    ] {
        reloj.son_las(ahora).await;
        let (suscripcion, en_solo_ver) = plan_de(&reloj.base, bodega).await;
        let hoy = dia(&ahora[..10]);
        let (plan, pago) = if bodega == A {
            (Negocio, None)
        } else {
            (Basico, Some(dia("2027-03-01")))
        };
        let plazo = Plazo {
            prueba: dia("2027-01-07"),
            pago,
        };
        let espera = Suscripcion {
            hoy,
            plan,
            plazo,
            cambio_hoy: false,
        };
        assert_eq!(suscripcion, espera, "{ahora}");
        let sale: (Situacion, _, _) = (
            suscripcion.plazo.situacion(hoy),
            suscripcion.plazo.vende_hasta(),
            suscripcion.plazo.quedan(hoy),
        );
        assert_eq!(sale, (estado, dia(vende_hasta), quedan), "{ahora}");
        // La columna de la base dice lo mismo que `dominio`.
        assert_eq!(en_solo_ver, [estado == SoloVer; 2], "{ahora}");
    }
}

/// `cambio_hoy`: el administrador movió el plan ese día de Lima, y hay un pago que vale.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_cambio_hoy_dura_ese_dia_de_lima_y_pide_un_pago(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    prueba.sembrar_administradores().await;
    prueba.prueba_hasta(A, numero_de("2027-01-07")).await;
    let reloj = prueba.con_reloj().await;
    let casos = [
        ("2027-02-06 00:00:00", "2027-02-06 00:00:00", true),
        ("2027-02-06 00:00:00", "2027-02-06 23:59:59", true),
        ("2027-02-06 00:00:00", "2027-02-07 00:00:00", false),
        ("2027-02-06 23:59:59", "2027-02-06 23:59:59", true),
        ("2027-02-06 23:59:59", "2027-02-07 00:00:00", false),
        // De noche en Lima ya es el día siguiente en UTC.
        ("2027-02-06 08:00:00", "2027-02-06 20:00:00", true),
        ("2027-02-06 08:00:00", "2028-02-06 08:00:00", false),
    ];
    let mirar = async |con_pago: bool, cuando: &str| {
        for (movido, ahora, el_mismo_dia) in casos {
            movido_el(&prueba, A, movido).await;
            reloj.son_las(ahora).await;
            let mut lectura = reloj.base.leer(A).await.unwrap();
            let suscripcion = lectura.suscripcion().await.unwrap();
            let espera = con_pago && el_mismo_dia;
            assert_eq!(
                suscripcion.cambio_hoy, espera,
                "{cuando}: {movido}, {ahora}"
            );
        }
    };
    mirar(false, "nunca pagó").await;
    let marzo = numero_de("2027-03-01");
    prueba.sembrar_pago_hasta(A, 0xC1, "negocio", marzo).await;
    mirar(true, "pagó").await;
    prueba
        .sembrar_pago_hasta(A, 0xC2, "basico", marzo + 31)
        .await;
    comun::panel::deshecha(&prueba.base, A, 0xC2).await;
    mirar(true, "se deshizo el segundo pago y vale el primero").await;
    comun::panel::deshecha(&prueba.base, A, 0xC1).await;
    mirar(false, "se deshizo el único pago").await;
}

// --- CA-9 y CA-10: lo que no se guarda en «Solo ver» ---

const FOTO: Uuid = Uuid::from_u128(0xF1);

/// Con qué escribir: un cliente, una venta, un pago, un gasto, una foto y dos productos.
async fn con_de_todo(prueba: &Prueba) {
    prueba.abrir().await;
    prueba.sembrar_administradores().await;
    prueba.con_stock(QUIEN_A, PAN, 46).await;
    prueba.con_stock(QUIEN_A, LECHE, 24).await;
    prueba.sembrar_cliente(QUIEN_A, CARMEN).await;
    let hace_un_dia = ahora() - DIA;
    prueba
        .sembrar_fiado(QUIEN_A, 0x91, CARMEN, 1700, hace_un_dia)
        .await;
    prueba
        .sembrar_pago(
            QUIEN_A,
            pago(0x71, CARMEN, 700, Medio::YapePlin),
            0,
            hace_un_dia,
        )
        .await;
    prueba
        .sembrar_venta(QUIEN_A, Some(0x92), &[(PAN.id, 5, 30)])
        .await;
    let (leche, gasto) = (Uuid::from_u128(LECHE.id), Uuid::from_u128(0x61));
    prueba
        .sql(&format!(
            "UPDATE productos SET foto = '{FOTO}' WHERE id = '{leche}';
             INSERT INTO gastos (bodega_id, id, concepto, monto, fecha, usuario_id)
             VALUES ('{A}', '{gasto}', 'Luz inventada', 8640, current_date, '{}')",
            QUIEN_A.usuario
        ))
        .await;
    prueba.ventas_de_hace(20).await;
}

async fn poner_foto(base: &Base) -> Result<(), Error> {
    let mut escritura = base.escribir(A).await?;
    let otra = Uuid::from_u128(0xF2);
    escritura
        .poner_foto(Uuid::from_u128(PAN.id), otra, None)
        .await?;
    escritura.confirmar().await
}

async fn quitar_foto(base: &Base) -> Result<(), Error> {
    let mut escritura = base.escribir(A).await?;
    escritura
        .quitar_foto(Uuid::from_u128(LECHE.id), FOTO)
        .await?;
    escritura.confirmar().await
}

async fn anotar_gasto(base: &Base) -> Result<(), Error> {
    let mut escritura = base.escribir(A).await?;
    let hoy = escritura.hoy().await?;
    let gasto = GastoNuevo {
        id: Uuid::from_u128(0x62),
        concepto: &Concepto::leer("Agua inventada").unwrap(),
        monto: Dinero::centimos(500),
        fecha: hoy,
    };
    escritura.anotar_gasto(QUIEN_A, hoy, gasto).await?;
    escritura.confirmar().await
}

async fn quitar_gasto(base: &Base) -> Result<(), Error> {
    let mut escritura = base.escribir(A).await?;
    escritura
        .quitar_gasto(QUIEN_A, Uuid::from_u128(0x61))
        .await?;
    escritura.confirmar().await
}

/// Todo lo que «No entra» de «Qué se puede en «Solo ver»», una vez cada uno.
async fn anotar_de_todo(base: &Base) -> Vec<(&'static str, Result<(), Error>)> {
    let mas_cara = Pedido {
        precio: 480,
        edicion: Some(1),
        ..LECHE
    };
    let llego = Llego {
        id: 0x51,
        producto: PAN.id,
        por_kilo: false,
        cantidad: 10,
        precio: None,
        compra: None,
    };
    let cuenta = Cuenta {
        id: 0x52,
        producto: LECHE.id,
        por_kilo: false,
        habia: 24,
        hay: 20,
        motivo: Motivo::Conteo,
    };
    let corregida = Escrito {
        nombre: "Sra. Carmen del 5",
        ..CARMEN
    };
    let paga = pago(0x72, CARMEN, 300, Medio::YapePlin);
    vec![
        (
            "crear un producto",
            intentar(base, QUIEN_A, PINA).await.map(drop),
        ),
        (
            "editar un producto",
            intentar(base, QUIEN_A, mas_cara).await.map(drop),
        ),
        ("poner una foto", poner_foto(base).await),
        ("quitar una foto", quitar_foto(base).await),
        (
            "llegó mercadería",
            intentar_recibir(base, QUIEN_A, llego).await.map(drop),
        ),
        (
            "corregir el stock",
            intentar_corregir(base, QUIEN_A, cuenta).await.map(drop),
        ),
        (
            "crear un cliente",
            intentar_crear(base, QUIEN_A, LUCIA).await.map(drop),
        ),
        (
            "corregir un cliente",
            intentar_corregir_cliente(base, QUIEN_A, corregida, 1)
                .await
                .map(drop),
        ),
        (
            "anotar un pago",
            intentar_pagar(base, QUIEN_A, paga).await.map(drop),
        ),
        (
            "anular un pago",
            intentar_anular_pago(base, QUIEN_A, 0x71).await.map(drop),
        ),
        (
            "anular una venta",
            intentar_anular(base, QUIEN_A, 0x92, ahora())
                .await
                .map(drop),
        ),
        ("anotar un gasto", anotar_gasto(base).await),
        ("quitar un gasto", quitar_gasto(base).await),
    ]
}

/// CA-9: nada de eso se guarda en «Solo ver», y no cambia ninguna fila. Al activar, todo entra en el
/// pedido siguiente. Deshecho ese pago, otra vez nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_lo_que_no_se_guardaba_entra_apenas_se_activa(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    con_de_todo(&prueba).await;
    let base = &prueba.base;
    prueba.vencer(A, ahora() - HORA).await;

    let foto = prueba.foto().await;
    for (que, sale) in anotar_de_todo(base).await {
        let error = sale.expect_err(que);
        assert!(es_solo_ver(&error), "{que}: {error:?}");
    }
    assert_eq!(prueba.foto().await, foto);

    prueba.reactivar(A, 0xC1).await;
    for (que, sale) in anotar_de_todo(base).await {
        assert!(sale.is_ok(), "{que}: {sale:?}");
    }
    let deuda = "SELECT deuda::text FROM clientes WHERE nombre = 'Sra. Carmen del 5'";
    // 1700 fiados, el pago de 700 anulado y uno nuevo de 300.
    assert_eq!(prueba.texto(deuda).await, "1400");

    comun::panel::deshecha(base, A, 0xC1).await;
    let otra = Escrito {
        id: 0xC9,
        nombre: "Don Inventado",
        celular: Some("900000003"),
    };
    let error = intentar_crear(base, QUIEN_A, otra).await.unwrap_err();
    assert!(es_solo_ver(&error), "{error:?}");
    let foto = prueba.foto().await;
    drop(intentar_crear(base, QUIEN_A, otra).await);
    assert_eq!(prueba.foto().await, foto);
}

/// «Ya revisé» sí se guarda, y solo se reconoce como «Solo ver» lo que lo es.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_ya_revise_se_guarda_y_otro_error_no_se_confunde(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    let llega = ahora();
    prueba.vencer(A, llega - HORA).await;
    vendida(base, QUIEN_A, &hecha(0x91, llega, llega - 4 * MINUTO)).await;

    let mut escritura = base.escribir(A).await.unwrap();
    assert!(escritura.esta_en_solo_ver());
    assert_eq!(escritura.revisar_marcadas(1).await.unwrap(), 0);
    escritura.confirmar_aunque_solo_ver().await.unwrap();
    let hasta = "SELECT string_agg(revisadas_hasta::text, ' ' ORDER BY id) FROM bodegas";
    assert_eq!(prueba.texto(hasta).await, "1 0");

    let no_hay = base.escribir(Uuid::from_u128(0xFF)).await;
    let Err(error) = no_hay else {
        panic!("no existe y se pudo escribir")
    };
    assert!(!es_solo_ver(&error), "{error:?}");
    // La otra bodega no está en «Solo ver», y guarda.
    let escritura = base.escribir(B).await.unwrap();
    assert!(!escritura.esta_en_solo_ver());
    escritura.confirmar().await.unwrap();
}

// --- CA-5: ventas que llegan ---

/// Una de 1.50 por «Otro monto», hecha a esa hora en un celular bien puesto, y que llega a esa otra.
fn hecha(id: u128, llega: i64, hora: i64) -> DeVenta<LineaVendida> {
    DeVenta {
        hora,
        reloj: llega,
        llega,
        ..venta(id, &[otro(150)], YAPE)
    }
}

fn que_paso(vendido: &Vendido) -> &'static str {
    match vendido {
        Vendido::Nueva(_) => "nueva",
        Vendido::Repetida { .. } => "repetida",
        Vendido::FueraDePlazo => "fuera de plazo",
        Vendido::TardeEnSoloVer => "tarde en solo ver",
        Vendido::EnEspera => "en espera",
        Vendido::YaGuardada => "ya guardada",
        Vendido::NoExiste => "no existe",
        Vendido::ClienteNoExiste => "cliente no existe",
    }
}

/// La tabla, fila por fila. En A «Solo ver» empezó hace 10 horas, como el 12 a las 10:00 a. m.; en B, hace
/// 8 días y 9 horas, como el 20 a las 9:00 a. m.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_ventas_que_llegan_fila_por_fila(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    prueba.sembrar_administradores().await;
    let base = &prueba.base;
    let llega = ahora();
    let (el_12, de_b) = (llega - 10 * HORA, llega - 8 * DIA - 9 * HORA);
    prueba.vencer(A, el_12).await;
    prueba.vencer(B, de_b).await;

    let de_a = [
        // El 11 a las 11:00 p. m.
        hecha(0x91, llega, el_12 - HORA),
        hecha(0x92, llega, el_12 + 5 * MINUTO),
        hecha(0x93, llega, el_12 + 5 * MINUTO + SEGUNDO),
    ];
    for pedida in &de_a {
        vendida(base, QUIEN_A, pedida).await;
    }
    assert_eq!(
        prueba.marcas_de(A).await,
        ["91 {}", "92 {}", "93 {en_solo_ver}"]
    );

    let el_14 = de_b + 2 * DIA + 18 * HORA;
    // Dos años adelantado: el 14 a las 6:00 p. m., y el 11, que corrigió su hora antes de enviar.
    let adelantado = DeVenta {
        hora: el_14 + DOS_ANIOS,
        reloj: llega + DOS_ANIOS,
        ..hecha(0x94, llega, 0)
    };
    let corregido = hecha(0x95, llega, de_b - HORA + DOS_ANIOS);
    let el_15 = hecha(0x93, llega, de_b + 3 * DIA + SEGUNDO);
    for pedida in [
        hecha(0x91, llega, el_14),
        hecha(0x92, llega, de_b + 3 * DIA),
        adelantado,
        corregido,
    ] {
        vendida(base, QUIEN_B, &pedida).await;
    }
    let foto = prueba.foto().await;
    let sale = vender(base, QUIEN_B, &el_15).await;
    assert_eq!(sale, Vendido::TardeEnSoloVer);
    assert_eq!(prueba.foto().await, foto);
    assert_eq!(
        prueba.marcas_de(B).await,
        [
            "91 {en_solo_ver}",
            "92 {en_solo_ver}",
            "94 {en_solo_ver,hora_corregida}",
            "95 {en_solo_ver,hora_corregida}",
        ]
    );
    // La del celular adelantado queda el 14; la que se corrigió, cuando llegó.
    let horas = "floor(extract(epoch FROM v.hora) * 1000)::bigint";
    let horas = prueba.de_las_ventas(B, horas).await;
    assert_eq!(horas[2..], [el_14.to_string(), llega.to_string()]);

    // Ya activadas, ninguna lleva la marca, y la que no entraba entra con «Probar otra vez».
    for (bodega, quien, pago) in [(A, QUIEN_A, 0xC1), (B, QUIEN_B, 0xC2)] {
        prueba.reactivar(bodega, pago).await;
        let desde = prueba.solo_ver_desde(bodega).await[0];
        assert!(desde > llega + 30 * DIA, "sigue en «Solo ver»");
        for (id, hora) in (0xA1..).zip([
            el_12 + 5 * MINUTO + SEGUNDO,
            el_14,
            de_b + 3 * DIA + SEGUNDO,
            llega - 4 * MINUTO,
        ]) {
            vendida(base, quien, &hecha(id, llega, hora)).await;
        }
    }
    vendida(base, QUIEN_B, &el_15).await;
    let sin_marca = ["a1 {}", "a2 {}", "a3 {}", "a4 {}"];
    assert_eq!(prueba.marcas_de(A).await[3..], sin_marca);
    let de_b = prueba.marcas_de(B).await;
    assert_eq!(de_b[4..8], sin_marca);
    assert_eq!(de_b[8..], ["93 {}"]);
}

/// Solo se mira si ya está en «Solo ver»: en la gracia, ni marca ni rechazo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_antes_de_solo_ver_no_se_marca(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let llega = ahora();
    // Está en la gracia: acaba en un día.
    prueba.vencer(A, llega + DIA).await;
    let adelantada = hecha(0x92, llega, llega + 3 * DIA);
    for pedida in [hecha(0x91, llega, llega - 9 * DIA), adelantada] {
        vendida(&prueba.base, QUIEN_A, &pedida).await;
    }
    assert_eq!(prueba.marcas_de(A).await, ["91 {}", "92 {hora_corregida}"]);
}

/// «Vender va en este orden»: repetida, ya guardada, el cierre del celular, «Solo ver», y lo que no existe.
/// Lo de la espera, en `base_solo_ver_tope.rs`.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_en_que_orden_se_mira_una_venta(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    let llega = ahora();
    let desde = llega - 8 * DIA;
    prueba.vencer(A, desde).await;
    // Su celular iba 1 hora adelantado y se corrigió antes del primer envío: no se le miró el plazo.
    // Al repetirla ya se sabe que se hizo tarde.
    let primera = hecha(0x91, llega - 2 * HORA, llega - HORA);
    vendida(base, QUIEN_A, &primera).await;
    let tarde = desde + 4 * DIA;
    let sin_producto = |id, hora| DeVenta {
        lineas: vec![(PAN.id, 1, 30)],
        ..venta_a_las(id, llega, hora)
    };
    let a_nadie = |id, hora| DeVenta {
        pago: fiado(CARMEN),
        ..hecha(id, llega, hora)
    };
    let cerrado = |pedida| DeVenta {
        cuando: Cuando::FueraDePlazo,
        ..pedida
    };
    let foto = prueba.foto().await;
    for (caso, sale, espera) in [
        (
            "repetida, y ahora fuera de los 3 días",
            vender(base, QUIEN_A, &hecha(0x91, llega, llega - HORA)).await,
            "repetida",
        ),
        (
            "repetida, con el celular cerrado",
            vender(base, QUIEN_A, &cerrado(hecha(0x91, llega, llega - HORA))).await,
            "repetida",
        ),
        (
            "ese identificador es de otra, y fuera de los dos plazos",
            vender(base, QUIEN_A, &cerrado(hecha(0x91, llega, tarde))).await,
            "ya guardada",
        ),
        (
            "fuera de los dos plazos",
            vender(base, QUIEN_A, &cerrado(hecha(0x92, llega, tarde))).await,
            "fuera de plazo",
        ),
        (
            "tarde, y no hay ese producto",
            vender(base, QUIEN_A, &sin_producto(0x92, tarde)).await,
            "tarde en solo ver",
        ),
        (
            "tarde, y no hay ese cliente",
            vender(base, QUIEN_A, &a_nadie(0x92, tarde)).await,
            "tarde en solo ver",
        ),
        (
            "a tiempo, y no hay ese producto",
            vender(base, QUIEN_A, &sin_producto(0x92, desde + DIA)).await,
            "no existe",
        ),
        (
            "a tiempo, y no hay ese cliente",
            vender(base, QUIEN_A, &a_nadie(0x92, desde + DIA)).await,
            "cliente no existe",
        ),
    ] {
        assert_eq!(que_paso(&sale), espera, "{caso}");
    }
    assert_eq!(prueba.foto().await, foto);
}

/// Como [`hecha`], con una línea de producto.
fn venta_a_las(id: u128, llega: i64, hora: i64) -> DeVenta<(u128, i64, i64)> {
    DeVenta {
        hora,
        reloj: llega,
        llega,
        ..venta(id, &[(PAN.id, 1, 30)], YAPE)
    }
}

/// Un fiado y una con producto entran igual: sube la deuda, baja el stock y responden como siempre. El
/// motivo sale el último, también si después se anuló.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_un_fiado_sube_la_deuda_y_el_motivo_sale_el_ultimo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    prueba.con_stock(QUIEN_A, PAN, 46).await;
    prueba.sembrar_cliente(QUIEN_A, CARMEN).await;
    let llega = ahora();
    // Contado hace una hora: la venta de hace 9 llega tras contar.
    prueba.movido_en(llega - HORA).await;
    prueba.vencer(A, llega - 10 * HORA).await;
    let de_todo = DeVenta {
        lineas: vec![(PAN.id, 5, 40)],
        pago: fiado(CARMEN),
        total: Some(100),
        hora: llega - 9 * HORA + DOS_ANIOS,
        reloj: llega + DOS_ANIOS,
        cuando: Cuando::Este(Momento {
            hora: llega - 9 * HORA,
            corregida: true,
            cierre: Some(llega - 9 * HORA - 30 * MINUTO),
        }),
        ..venta_a_las(0x91, llega, 0)
    };
    let carmen = fiada(base, QUIEN_A, &de_todo).await;
    assert_eq!(carmen.deuda, 200);
    let respuesta = vendida(
        base,
        QUIEN_A,
        &venta_a_las(0x92, llega, llega - 30 * MINUTO),
    )
    .await;
    assert_eq!(respuesta[0].stock, 40);
    prueba.sembrar_anulacion(QUIEN_A, 0x92).await;

    let mut lectura = base.leer(A).await.unwrap();
    let marcadas = lectura.ventas_marcadas(None).await.unwrap().unwrap();
    drop(lectura);
    let vistas: Vec<_> = marcadas
        .ventas
        .iter()
        .map(|m| (m.venta.id.as_u128(), m.venta.anulada, m.motivos.len()))
        .collect();
    assert_eq!(vistas, [(0x92, true, 1), (0x91, false, 6)]);
    let [anulada, entera] = &marcadas.ventas[..] else {
        panic!("{marcadas:?}")
    };
    assert_eq!(anulada.motivos, [PorQue::EnSoloVer]);
    assert_eq!(entera.motivos.last(), Some(&PorQue::EnSoloVer));
    assert!(matches!(entera.motivos[0], PorQue::TrasUnCierre { .. }));
    assert!(matches!(entera.motivos[4], PorQue::LlegoTrasContar(_)));
    assert!(ver(base, A, 0x92).await.unwrap().anulada.is_some());
}

// --- CA-7: el cierre de un celular y «Solo ver» a la vez ---

/// Basta que una de las dos reglas rechace; y si las dos marcan, van las dos marcas.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_basta_que_una_rechace_y_las_dos_marcas_van_juntas(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    let base = &prueba.base;
    let llega = ahora();
    let desde = llega - 8 * DIA;
    prueba.vencer(A, desde).await;
    let cerrada = |id, hora, cierre| DeVenta {
        cuando: Cuando::Este(Momento {
            hora,
            corregida: false,
            cierre,
        }),
        ..hecha(id, llega, hora)
    };
    let dos_dias = desde + 2 * DIA;
    let antes = desde - 2 * DIA;
    for (pedida, espera) in [
        (cerrada(0x91, dos_dias, Some(desde + DIA)), "nueva"),
        (cerrada(0x92, dos_dias, None), "nueva"),
        (cerrada(0x93, antes, Some(antes - DIA)), "nueva"),
        (cerrada(0x94, antes, None), "nueva"),
        // El plan la rechaza y el cierre no, y al revés. Las dos.
        (
            cerrada(0x95, desde + 5 * DIA, Some(desde + 4 * DIA)),
            "tarde en solo ver",
        ),
        (
            DeVenta {
                cuando: Cuando::FueraDePlazo,
                ..hecha(0x96, llega, dos_dias)
            },
            "fuera de plazo",
        ),
        (
            DeVenta {
                cuando: Cuando::FueraDePlazo,
                ..hecha(0x97, llega, desde + 5 * DIA)
            },
            "fuera de plazo",
        ),
    ] {
        let sale = intentar_vender(base, QUIEN_A, &pedida).await.unwrap();
        assert_eq!(que_paso(&sale), espera, "{:x}", pedida.id);
    }
    assert_eq!(
        prueba.marcas_de(A).await,
        [
            "91 {en_solo_ver,tras_un_cierre}",
            "92 {en_solo_ver}",
            "93 {tras_un_cierre}",
            "94 {}",
        ]
    );
    // El día en que se hizo la que lleva las dos es el suyo.
    let dia = "to_char(v.hora AT TIME ZONE 'America/Lima', 'YYYY-MM-DD')";
    let suyo = (dos_dias - 5 * HORA).div_euclid(DIA);
    assert_eq!(prueba.de_las_ventas(A, dia).await[0], escrito(suyo));
}
