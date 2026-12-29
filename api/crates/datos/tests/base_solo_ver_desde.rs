//! Spec 022, CA-10: desde cuándo está una bodega en «Solo ver». Lo calcula la base, y aquí se compara con
//! las fechas de `contrato/valores.md`, escritas a mano, y con `Plazo`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::clientes::{CARMEN, intentar_crear};
use comun::panel::{EJEMPLO, activacion, activada, desde, deshecha};
use comun::resumen::{dia_de_numero, dia_numero, escrito, lima, numero_de};
use comun::ventas::{DIA, DeVenta, MINUTO, YAPE, ahora, otro, vender, vendida, venta};
use comun::{A, B, QUIEN_A, en_ese_orden, preparar};
use datos::{Deshecha, LineaVendida, Vendido, es_solo_ver};
use dominio::celulares::Plan::Basico;
use dominio::suscripcion::{Plazo, Situacion};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use uuid::Uuid;

const HORA: i64 = 60 * MINUTO;

/// Una de 1.50 por «Otro monto», hecha a esa hora en un celular bien puesto, y que llega a esa otra.
fn hecha(id: u128, llega: i64, hora: i64) -> DeVenta<LineaVendida> {
    DeVenta {
        hora,
        reloj: llega,
        llega,
        ..venta(id, &[otro(150)], YAPE)
    }
}

/// «Desde cuándo», las dos primeras filas: las 00:00 de Lima que siguen al último día de gracia.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_empieza_a_las_00_00_tras_el_ultimo_dia_de_gracia(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    prueba.sembrar_administradores().await;
    prueba.prueba_hasta(A, numero_de("2027-01-07")).await;
    // Lo que se movió antes de que se acabe no cuenta.
    let se_movio = async |cuando: &str| {
        prueba
            .sql(&format!(
                "UPDATE bodegas SET suscripcion_en = '{cuando}-05'"
            ))
            .await;
        prueba.solo_ver_desde(A).await[0]
    };
    let desde = se_movio("2026-12-22 10:00:00").await;
    assert_eq!(desde, lima("2027-01-12 00:00:00"));
    // Un pago que cubre menos que la prueba no la acorta.
    prueba
        .sembrar_pago_hasta(A, 0xC1, "basico", numero_de("2027-01-03"))
        .await;
    let desde = se_movio("2026-12-22 10:00:00").await;
    assert_eq!(desde, lima("2027-01-12 00:00:00"));
    prueba
        .sembrar_pago_hasta(A, 0xC2, "basico", numero_de("2027-02-07"))
        .await;
    for movido in ["2026-12-22 10:00:00", "2027-02-11 23:59:59"] {
        let desde = se_movio(movido).await;
        assert_eq!(desde, lima("2027-02-12 00:00:00"), "{movido}");
    }
    // Y si se movió después, vale eso.
    for movido in ["2027-02-12 00:00:01", "2027-02-20 17:30:00"] {
        assert_eq!(se_movio(movido).await, lima(movido));
    }
}

/// Las filas de «ya vencida al deshacer su pago», y su contrario: con la prueba todavía en curso, deshacer
/// no la deja en «Solo ver».
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_al_deshacer_empieza_en_ese_momento_si_ya_estaba_vencida(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    prueba.sembrar_administradores().await;
    let base = &prueba.base;
    let hoy = prueba.hoy_en_lima().await;
    let llega = ahora();
    prueba.vencer(A, llega - 8 * DIA).await;

    let antes = prueba.ahora().await;
    prueba.reactivar(A, 0xC1).await;
    let despues = prueba.ahora().await;
    let [desde_a, movido] = prueba.solo_ver_desde(A).await;
    // Un mes desde hoy, y 5 días más. Cada día va hasta las 05:00 UTC del siguiente.
    let en_un_mes = prueba.mas_meses(hoy, 1).await;
    assert_eq!(desde_a, (en_un_mes + 5) * DIA + 5 * HORA);
    assert!((antes..=despues).contains(&movido));

    let antes = prueba.ahora().await;
    deshecha(base, A, 0xC1).await;
    let despues = prueba.ahora().await;
    let [desde_a, movido] = prueba.solo_ver_desde(A).await;
    assert!((antes..=despues).contains(&desde_a), "{desde_a}");
    assert_eq!(desde_a, movido);
    // Deshacerlo otra vez no la mueve: no cambió nada.
    deshecha(base, A, 0xC1).await;
    assert_eq!(prueba.solo_ver_desde(A).await, [desde_a, movido]);
    // Y en ese mismo momento ya no se anota nada.
    let error = intentar_crear(base, QUIEN_A, CARMEN).await.unwrap_err();
    assert!(es_solo_ver(&error), "{error:?}");

    // B sigue en su prueba: 16 días desde hoy, y 5 más.
    let queda = prueba.mas_meses(hoy + 16, 1).await;
    activada(base, B, activacion(0xC2, Basico, 1, 3000, queda)).await;
    assert_eq!(
        prueba.solo_ver_desde(B).await[0],
        (queda + 5) * DIA + 5 * HORA
    );
    deshecha(base, B, 0xC2).await;
    assert_eq!(
        prueba.solo_ver_desde(B).await[0],
        (hoy + 21) * DIA + 5 * HORA
    );
}

/// Venció el 12, pagó ese día y vendió hasta el 20, cuando se deshace el pago. Ninguna de esas ventas se
/// rechaza ni se marca: ni las que entraron antes, ni las que estaban en la cola.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_deshacer_el_20_un_pago_del_12_no_rechaza_ninguna_venta(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    prueba.sembrar_administradores().await;
    let base = &prueba.base;
    let llega = ahora();
    let el_12 = llega - 8 * DIA;
    prueba.vencer(A, el_12).await;
    prueba.reactivar(A, 0xC1).await;
    for (id, dias) in (0x91..).zip(0..=8) {
        vendida(base, QUIEN_A, &hecha(id, llega, el_12 + dias * DIA)).await;
    }
    deshecha(base, A, 0xC1).await;
    let llega = ahora();
    let mut esperadas: Vec<String> = (0x91..=0x99).map(|id| format!("{id:x} {{}}")).collect();
    for (id, dias) in (0xA1..).zip(0..=8) {
        vendida(base, QUIEN_A, &hecha(id, llega, el_12 + dias * DIA)).await;
        esperadas.push(format!("{id:x} {{}}"));
    }
    assert_eq!(prueba.marcas_de(A).await, esperadas);
}

/// La venta y «Deshacer» a la vez, en los dos órdenes: entra una vez y sin marca, porque se hizo cuando
/// todavía se podía.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_una_venta_que_se_cruza_con_deshacer(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.abrir().await;
    prueba.sembrar_administradores().await;
    prueba.vencer(A, ahora() - 8 * DIA).await;
    let mut esperadas = Vec::new();
    for (pago, primero_deshacer) in [(0xC1_u128, true), (0xC2, false)] {
        prueba.reactivar(A, pago).await;
        let id = pago - 0x30;
        let llega = ahora();
        // `None` deshace.
        let vende = Some(hecha(id, llega, llega - HORA));
        let pedidos = if primero_deshacer {
            [None, vende]
        } else {
            [vende, None]
        };
        let salen = en_ese_orden(&prueba, A, pedidos, |base, pedido| async move {
            match pedido {
                Some(pedida) => {
                    let sale = vender(&base, QUIEN_A, &pedida).await;
                    assert!(matches!(sale, Vendido::Nueva(_)), "{sale:?}");
                    "vendida"
                }
                None => {
                    let id = Uuid::from_u128(pago);
                    let sale = base.deshacer(desde(EJEMPLO), A, id).await.unwrap();
                    assert!(matches!(sale, Deshecha::Lista(_)));
                    "deshecha"
                }
            }
        })
        .await;
        assert_ne!(salen[0], salen[1]);
        esperadas.push(format!("{id:x} {{}}"));
    }
    assert_eq!(prueba.marcas_de(A).await, esperadas);
}

/// Generador SplitMix64: la misma semilla da siempre los mismos números.
struct Azar(u64);

impl Azar {
    fn entre(&mut self, minimo: i64, maximo: i64) -> i64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        minimo + (z % (maximo - minimo + 1).unsigned_abs()).cast_signed()
    }
}

/// Los 5 días de gracia están en dos lugares: en `dominio` y en la columna de la base. En 400 fechas al
/// azar, de 2027 a 2031, las dos dicen lo mismo que una tercera cuenta hecha aquí, un segundo antes, en el
/// momento y en cualquier otro. Tampoco cambia con la zona horaria de quien escribe la fila.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_en_400_fechas_al_azar_la_base_y_dominio_dicen_lo_mismo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    let reloj = prueba.con_reloj().await;
    let mut azar = Azar(22);
    let primero = numero_de("2027-01-01");
    let [mut vencidas, mut movidas] = [0; 2];
    for n in 0..400_u32 {
        let fin_prueba = primero + azar.entre(0, 1_600);
        let fin_pago = (azar.entre(0, 2) > 0).then(|| fin_prueba + azar.entre(-60, 400));
        let fin = fin_pago.map_or(fin_prueba, |pago| pago.max(fin_prueba));
        // A las 00:00 de Lima, que son las 05:00 en UTC, después de 5 días más.
        let sin_gracia = (fin + 5) * DIA + 5 * HORA;
        let movido = match azar.entre(0, 2) {
            0 => sin_gracia + azar.entre(-2_000, 2_000) * 1000,
            1 => sin_gracia + azar.entre(-30 * DIA, 30 * DIA),
            _ => lima("2026-12-22 10:00:00"),
        };
        let empieza = sin_gracia.max(movido);
        let ahora = match azar.entre(0, 3) {
            0 => empieza - 1000,
            1 => empieza,
            _ => empieza + azar.entre(-40 * DIA, 40 * DIA),
        }
        .max(movido);
        let bodega = Uuid::from_u128(0x2200_0000 + u128::from(n));
        let zona = ["America/Lima", "UTC", "Asia/Tokyo", "America/New_York"][n as usize % 4];
        let dia = |numero: i64| {
            format!(
                "'{}'::timestamp AT TIME ZONE 'America/Lima'",
                escrito(numero)
            )
        };
        prueba
            .sql(&format!(
                "SET timezone TO '{zona}';
                 INSERT INTO bodegas (id, nombre, prueba_hasta, pago_hasta, suscripcion_en)
                 VALUES ('{bodega}', 'Bodega inventada', {}, {},
                         timestamptz '1970-01-01 00:00:00+00' + {movido} * interval '1 millisecond')",
                dia(fin_prueba),
                fin_pago.map_or("NULL".to_owned(), dia)
            ))
            .await;
        let caso =
            format!("{n}: prueba {fin_prueba}, pago {fin_pago:?}, {movido}, {ahora}, {zona}");
        assert_eq!(
            prueba.solo_ver_desde(bodega).await,
            [empieza, movido],
            "{caso}"
        );

        let hoy = dia_de_numero((ahora - 5 * HORA).div_euclid(DIA));
        let plazo = Plazo {
            prueba: dia_de_numero(fin_prueba),
            pago: fin_pago.map(dia_de_numero),
        };
        let solo_ver = ahora >= empieza;
        let segun_dominio = plazo.situacion(hoy) == Situacion::SoloVer;
        assert_eq!(segun_dominio, solo_ver, "{caso}");
        assert_eq!(dia_numero(plazo.vende_hasta()), fin + 4, "{caso}");

        reloj.es(ahora).await;
        let mut lectura = reloj.base.leer(bodega).await.unwrap();
        assert_eq!(
            lectura.esta_en_solo_ver().await.unwrap(),
            solo_ver,
            "{caso}"
        );
        let suscripcion = lectura.suscripcion().await.unwrap();
        assert_eq!((suscripcion.hoy, suscripcion.plazo), (hoy, plazo), "{caso}");
        drop(lectura);
        let escritura = reloj.base.escribir(bodega).await.unwrap();
        assert_eq!(escritura.esta_en_solo_ver(), solo_ver, "{caso}");
        let guardo = escritura.confirmar().await;
        assert_eq!(guardo.is_err(), solo_ver, "{caso}: {guardo:?}");
        assert!(guardo.is_ok() || es_solo_ver(&guardo.unwrap_err()));
        vencidas += u32::from(solo_ver);
        movidas += u32::from(movido > sin_gracia);
    }
    // El azar tocó de todo.
    for (que, veces) in [("vencidas", vencidas), ("movidas después", movidas)] {
        assert!((80..=320).contains(&veces), "{que}: {veces}");
    }
    // Lo pagado se puso sin su libro: aquí solo importan las fechas.
    prueba.sql("DELETE FROM bodegas").await;
}
