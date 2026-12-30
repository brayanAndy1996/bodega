//! Crear un código y usarlo para tener un PIN nuevo, contra PostgreSQL (spec 021, CA-1 a CA-5 y CA-7, en
//! lo que no depende de la ruta). Los valores salen de `contrato/valores.md`. Lo que pasa a la vez está
//! en `base_codigos_carreras.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::celulares::{DIA, HORA, MINUTO, entrar, modelo};
use comun::codigos::{
    CODIGO, OTRO_CODIGO, VENDEDOR, crear_codigo, cuando_se_creo, en, restablecer,
};
use comun::panel::{EJEMPLO, desde, poner_plan};
use comun::{
    A, B, CELULAR_A, DUENO_A, HUELLA_A, HUELLA_B, PIN_HASH, PIN_NUEVO, Prueba, QUIEN_A, QUIEN_B,
    celular, preparar,
};
use datos::{Base, Cierre, CodigoCreado, Huella, NuevoPin, Quien, Restablecer};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use uuid::Uuid;

/// La sesión que se abre con el código, en el celular 6.
const NUEVA: Huella = [6; 32];

impl Prueba {
    /// El dueño de A usa ese código en el celular 6.
    async fn usa(&self, codigo: &Huella) -> Option<i64> {
        let con = restablecer(en(QUIEN_A, 6), codigo, PIN_NUEVO, &NUEVA);
        cuando_se_creo(self.base.crear_pin_con_codigo(con).await.unwrap())
    }

    async fn sirve(&self, codigo: &Huella) -> bool {
        let sirve = self.base.codigo_de_pin_sirve(A, DUENO_A, codigo);
        sirve.await.unwrap()
    }

    async fn plan(&self, plan: &str) {
        self.sql(&poner_plan(plan, None)).await;
    }
}

// --- Crear ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_crear_un_codigo_no_cambia_nada_mas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_vendedor().await;
    prueba
        .abrir_a_mano(en(VENDEDOR, 1), 1, None, DIA, HORA)
        .await;
    prueba
        .sql("INSERT INTO intentos_ingreso VALUES (sha256('x'), ARRAY[now()], now() + interval '1 day')")
        .await;
    let antes = prueba.foto().await;
    let ahora = prueba.ahora().await;
    let mut de_quien = None;
    let creado = prueba
        .base
        .guardar_codigo_de_pin(desde(EJEMPLO), A, |persona| {
            de_quien = Some(persona);
            CODIGO
        });
    let CodigoCreado::Guardado { vence } = creado.await.unwrap() else {
        panic!("no se guardó");
    };
    // La huella se hace con la persona, para que un código no sirva a otra.
    assert_eq!(de_quien, Some(DUENO_A));
    let dentro_de_un_dia = ahora + DIA..=prueba.ahora().await + DIA + 1;
    assert!(dentro_de_un_dia.contains(&vence), "{vence}");
    assert_eq!(prueba.codigos_guardados().await, ["a|a1|c0"]);
    assert_eq!(prueba.foto().await, antes);
    let anotado = ["ejemplo|codigo_de_pin_creado|a|a1"];
    assert_eq!(prueba.bitacora_del_panel().await, anotado);
    // El PIN y las sesiones de antes siguen.
    assert!(prueba.base.sesion(&HUELLA_A).await.unwrap().is_some());
    let entro = entrar(&prueba.base, en(QUIEN_A, 2), PIN_HASH, &[2; 32]).await;
    assert!(entro.unwrap());
    assert!(prueba.sirve(&CODIGO).await);
}

/// Lo que vence se dice con la hora que quedó guardada, 24 horas exactas después.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_vence_24_horas_despues_de_crearse(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_vendedor().await;
    // El primero agrega la fila y el segundo la reemplaza.
    for codigo in [CODIGO, OTRO_CODIGO] {
        let creado = crear_codigo(&prueba.base, A, codigo).await;
        let CodigoCreado::Guardado { vence } = creado else {
            panic!("no se guardó: {creado:?}");
        };
        let guardado = "SELECT floor(extract(epoch FROM creado_en) * 1000)::bigint::text
                          FROM codigos_de_pin";
        let guardado: i64 = prueba.texto(guardado).await.parse().unwrap();
        assert!((0..=1).contains(&(vence - guardado - DIA)), "{vence}");
    }
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_01_sin_dueno_o_sin_bodega_no_se_crea(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_vendedor().await;
    prueba
        .sql(&format!(
            "UPDATE usuarios SET activo = false WHERE id = '{DUENO_A}'"
        ))
        .await;
    let antes = prueba.foto_entera().await;
    // Queda un vendedor activo, y no cuenta.
    let sin_dueno = crear_codigo(&prueba.base, A, CODIGO).await;
    assert_eq!(sin_dueno, CodigoCreado::SinDueno);
    let ninguna = Uuid::from_u128(0x404);
    let no_existe = crear_codigo(&prueba.base, ninguna, CODIGO).await;
    assert_eq!(no_existe, CodigoCreado::NoExiste);
    assert_eq!(prueba.foto_entera().await, antes);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_crear_otro_anula_el_anterior_y_empieza_de_nuevo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_vendedor().await;
    prueba.sembrar_codigo(QUIEN_A, &CODIGO, "23 hours").await;
    prueba.sembrar_codigo(QUIEN_B, &CODIGO, "1 hour").await;
    let ahora = prueba.ahora().await;
    let creado = crear_codigo(&prueba.base, A, OTRO_CODIGO).await;
    let CodigoCreado::Guardado { vence } = creado else {
        panic!("no se guardó: {creado:?}");
    };
    assert!(vence >= ahora + DIA, "heredó la hora del anterior");
    assert_eq!(prueba.codigos_guardados().await, ["a|a1|c1", "b|b1|c0"]);
    let antes = prueba.foto_entera().await;
    assert!(!prueba.sirve(&CODIGO).await);
    assert_eq!(prueba.usa(&CODIGO).await, None);
    assert_eq!(prueba.foto_entera().await, antes);
    assert!(prueba.sirve(&OTRO_CODIGO).await);
    assert!(prueba.usa(&OTRO_CODIGO).await.is_some());
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_sin_su_fila_no_se_crea_el_codigo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_vendedor().await;
    prueba.sembrar_codigo(QUIEN_A, &CODIGO, "1 hour").await;
    prueba.llenar("bitacora_admin").await;
    let antes = prueba.foto_entera().await;
    let creado = prueba
        .base
        .guardar_codigo_de_pin(desde(EJEMPLO), A, |_| OTRO_CODIGO);
    assert!(creado.await.is_err(), "no avisó");
    assert_eq!(prueba.foto_entera().await, antes);
}

// --- Usarlo ---

/// En Negocio, con sesiones del dueño abiertas, vencidas y ya cerradas, y otras del vendedor.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_usarlo_cambia_el_pin_y_cierra_las_demas(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_vendedor().await;
    let ahora = prueba.ahora().await;
    for (quien, n, celular, usado) in [
        (QUIEN_A, 1, 1, HORA),
        (QUIEN_A, 2, 2, 91 * DIA),
        (QUIEN_A, 3, 3, 9 * DIA),
        (QUIEN_A, 4, 4, 9 * DIA),
        // Otra del dueño, en el celular en que usa el código.
        (QUIEN_A, 5, 6, HORA),
        (VENDEDOR, 0x11, 1, HORA),
        (VENDEDOR, 0x12, 5, 2 * HORA),
        (VENDEDOR, 0x13, 5, 9 * DIA),
    ] {
        prueba
            .abrir_a_mano(en(quien, celular), n, None, 100 * DIA, usado)
            .await;
    }
    let cerradas = [
        (3, "salir", ahora - 3 * DIA),
        (4, "cerrado_por_el_dueno", ahora - 2 * DIA),
        (0x13, "salir", ahora - 4 * DIA),
    ];
    for (n, motivo, cuando) in cerradas {
        prueba.cerrar_en(n, motivo, cuando).await;
    }
    let creado = prueba.sembrar_codigo(QUIEN_A, &CODIGO, "3 hours").await;
    prueba.sembrar_codigo(QUIEN_B, &CODIGO, "3 hours").await;
    let del_panel = prueba.bitacora_del_panel().await;

    let antes = prueba.ahora().await;
    let samsung = modelo("Samsung SM-A145M");
    let con = Restablecer {
        modelo: Some(&samsung),
        ..restablecer(en(QUIEN_A, 6), &CODIGO, PIN_NUEVO, &NUEVA)
    };
    let restablecido = cuando_se_creo(prueba.base.crear_pin_con_codigo(con).await.unwrap());
    assert_eq!(restablecido, Some(creado), "cuándo se creó el código");
    let despues = prueba.ahora().await;

    let motivos = [
        "01|pin_restablecido",
        "02|pin_restablecido",
        "03|salir",
        "04|cerrado_por_el_dueno",
        "05|pin_restablecido",
        "06|-",
        "0a|pin_restablecido",
        "11|-",
        "12|-",
        "13|salir",
    ];
    assert_eq!(prueba.motivos(A).await, motivos);
    assert_eq!(prueba.motivos(B).await, ["0b|-"]);
    // Cada una dice cuándo se cerró; las de antes conservan su hora.
    let hora = async |n: u8| -> i64 {
        let hora = format!(
            "SELECT floor(extract(epoch FROM cerrada_en) * 1000)::bigint::text FROM sesiones
              WHERE huella = decode(repeat('{n:02x}', 32), 'hex')"
        );
        prueba.texto(&hora).await.parse().unwrap()
    };
    for n in [1, 2, 5, 0xA] {
        assert!((antes..=despues).contains(&hora(n).await), "{n:x}");
    }
    for (n, _, cuando) in cerradas {
        assert_eq!(hora(n).await, cuando, "{n:x}");
    }

    // Los tokens del dueño ya no entregan ventas ni lo hacen conocido; los del vendedor siguen igual.
    let numero = celular(CELULAR_A);
    let base = &prueba.base;
    for n in [1, 2, 3, 4, 5, 0xA] {
        assert_eq!(base.sesion(&[n; 32]).await.unwrap(), None, "{n:x}");
        assert_eq!(base.entrega(&[n; 32]).await.unwrap(), None, "{n:x}");
        let conocido = base.celular_conocido(&numero, &[n; 32]).await.unwrap();
        assert_eq!(conocido, None, "{n:x}");
    }
    for (n, dice) in [
        (1, Some(Cierre::PinRestablecido)),
        (2, Some(Cierre::PinRestablecido)),
        (3, None),
        (4, Some(Cierre::Dueno)),
        (5, Some(Cierre::PinRestablecido)),
        (6, None),
        (0xA, Some(Cierre::PinRestablecido)),
    ] {
        assert_eq!(base.por_que_se_cerro(&[n; 32]).await.unwrap(), dice, "{n}");
    }
    let del_vendedor = celular("900000002");
    for (n, sirve) in [(0x11, true), (0x12, true), (0x13, false)] {
        let sesion = base.sesion(&[n; 32]).await.unwrap();
        assert_eq!(sesion.is_some(), sirve, "{n:x}");
        assert!(base.entrega(&[n; 32]).await.unwrap().is_some(), "{n:x}");
        let conocido = base.celular_conocido(&del_vendedor, &[n; 32]).await;
        assert!(conocido.unwrap().is_some(), "{n:x}");
    }

    // La nueva sirve, y su celular es conocido con su modelo.
    let seis = en(QUIEN_A, 6);
    assert_eq!(base.sesion(&NUEVA).await.unwrap(), Some(seis));
    let conocido = base.celular_conocido(&numero, &NUEVA).await.unwrap();
    assert_eq!(conocido, Some(seis.dispositivo));
    let lista = base.celulares(seis, &NUEVA).await.unwrap().celulares;
    assert!(lista[0].este);
    assert_eq!(lista[0].modelo.as_deref(), Some("Samsung SM-A145M"));

    // Una sola fila, sin otra `ingreso`, y nada en la del panel. El código de B sigue.
    assert_eq!(prueba.anotado_en(A).await, ["a1|d6|pin_restablecido|-"]);
    assert_eq!(prueba.anotado_en(B).await, Vec::<String>::new());
    assert_eq!(prueba.bitacora_del_panel().await, del_panel);
    assert_eq!(prueba.codigos_guardados().await, ["b|b1|c0"]);

    // Entra el PIN nuevo y no el de antes. El del vendedor y el de B no cambiaron.
    for (quien, pin, n, entra) in [
        (en(QUIEN_A, 6), PIN_HASH, 0x21, false),
        (en(QUIEN_A, 6), PIN_NUEVO, 0x22, true),
        (en(VENDEDOR, 5), PIN_HASH, 0x23, true),
        (QUIEN_B, PIN_HASH, 0x24, true),
    ] {
        let entro = entrar(base, quien, pin, &[n; 32]).await.unwrap();
        assert_eq!(entro, entra, "{n:x}");
    }
}

/// El dueño entra aunque cinco celulares de otros estén abiertos, y no cierra ninguno.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_con_la_bodega_llena_se_entra_igual(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_vendedor().await;
    prueba.base.cerrar_sesion(&HUELLA_A, "salir").await.unwrap();
    for n in 1..=5 {
        prueba
            .abrir_a_mano(en(VENDEDOR, n), n, None, DIA, HORA)
            .await;
    }
    prueba.sembrar_codigo(QUIEN_A, &CODIGO, "1 hour").await;
    assert!(prueba.usa(&CODIGO).await.is_some());
    let motivos = ["01|-", "02|-", "03|-", "04|-", "05|-", "06|-", "0a|salir"];
    assert_eq!(prueba.motivos(A).await, motivos);
}

/// En Básico queda solo su celular: también sale el vendedor de los otros, y sigue el de ese mismo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_en_basico_queda_solo_el_suyo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_vendedor().await;
    prueba.plan("basico").await;
    for (quien, n, celular) in [(QUIEN_A, 1, 1), (VENDEDOR, 2, 2), (VENDEDOR, 3, 6)] {
        prueba
            .abrir_a_mano(en(quien, celular), n, None, DIA, HORA)
            .await;
    }
    prueba.sembrar_codigo(QUIEN_A, &CODIGO, "1 hour").await;
    assert!(prueba.usa(&CODIGO).await.is_some());
    let motivos = [
        "01|pin_restablecido",
        "02|otro_celular",
        "03|-",
        "06|-",
        "0a|pin_restablecido",
    ];
    assert_eq!(prueba.motivos(A).await, motivos);
    assert_eq!(prueba.motivos(B).await, ["0b|-"]);
    // Al vendedor no se le cambió nada: su celular sigue siendo conocido.
    let numero = celular("900000002");
    let conocido = prueba.base.celular_conocido(&numero, &[2; 32]);
    assert!(conocido.await.unwrap().is_some());
    assert_eq!(prueba.anotado_en(A).await, ["a1|d6|pin_restablecido|-"]);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_cambiar_el_pin_no_anula_el_codigo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_vendedor().await;
    prueba.sembrar_codigo(QUIEN_A, &CODIGO, "1 hour").await;
    let cambio = NuevoPin {
        quien: QUIEN_A,
        sesion: &HUELLA_A,
        anterior: PIN_HASH,
        nuevo: "hash-del-ladron",
    };
    assert!(prueba.base.cambiar_pin(cambio).await.unwrap());
    assert!(prueba.sirve(&CODIGO).await);
    assert!(prueba.usa(&CODIGO).await.is_some());
    assert_eq!(prueba.hash_de(QUIEN_A).await, PIN_NUEVO);
    let motivos = ["06|-", "0a|pin_restablecido"];
    assert_eq!(prueba.motivos(A).await, motivos);
}

// --- Cuándo ya no sirve ---

/// Con el reloj de la base puesto a mano: sirve a las 23:59:59 y no a las 24:00:00.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_vale_24_horas_exactas(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion.clone());
    prueba.sembrar_con_vendedor().await;
    prueba
        .sql("CREATE SCHEMA reloj; GRANT USAGE ON SCHEMA reloj TO mb_plataforma")
        .await;
    let plataforma = PgPoolOptions::new().max_connections(1).connect_lazy_with(
        conexion
            .username("mb_plataforma")
            .options([("search_path", "reloj,pg_catalog,public")]),
    );
    let base = Base::desde_grupos(plataforma.clone(), plataforma);
    for (caso, (ahora, vale)) in (1..).zip([
        ("2026-12-29 15:39:59", true),
        ("2026-12-29 15:39:59.999999", true),
        ("2026-12-29 15:40:00", false),
        ("2026-12-29 15:40:01", false),
        ("2027-12-29 15:39:59", false),
    ]) {
        prueba.sembrar_codigo(QUIEN_A, &CODIGO, "0").await;
        prueba
            .sql("UPDATE codigos_de_pin SET creado_en = '2026-12-28 15:40:00+00'")
            .await;
        for reloj in [
            "now",
            "clock_timestamp",
            "statement_timestamp",
            "transaction_timestamp",
        ] {
            prueba
                .sql(&format!(
                    "CREATE OR REPLACE FUNCTION reloj.{reloj}() RETURNS timestamptz LANGUAGE sql
                         STABLE AS $$ SELECT timestamptz '{ahora}+00' $$"
                ))
                .await;
        }
        let sirve = base.codigo_de_pin_sirve(A, DUENO_A, &CODIGO).await;
        assert_eq!(sirve.unwrap(), vale, "mirarlo a las {ahora}");
        let antes = prueba.foto_entera().await;
        let sesion = [0x30 + caso; 32];
        let con = restablecer(en(QUIEN_A, 6), &CODIGO, PIN_NUEVO, &sesion);
        let usado = cuando_se_creo(base.crear_pin_con_codigo(con).await.unwrap());
        // El 2026-12-28 15:40:00 UTC, en milisegundos.
        let creado = vale.then_some(1_798_472_400_000);
        assert_eq!(usado, creado, "usarlo a las {ahora}");
        if !vale {
            assert_eq!(prueba.foto_entera().await, antes, "{ahora}");
        }
    }
}

/// Errado, vencido, de otra persona o de otra bodega, ya usado, o de alguien que ya no está: no cambia
/// nada, y un código bueno sigue sirviendo después.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_04_un_codigo_que_no_sirve_no_cambia_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_vendedor().await;
    let base = &prueba.base;
    let topes = [[0x71; 32]];
    prueba
        .sql(
            "INSERT INTO intentos_ingreso
             VALUES (decode(repeat('71', 32), 'hex'), ARRAY[now()], now() + interval '1 day')",
        )
        .await;
    let probar = async |que: &str, quien: Quien, codigo: &Huella| {
        let antes = prueba.foto_entera().await;
        let con = Restablecer {
            topes: &topes,
            ..restablecer(en(quien, 6), codigo, PIN_NUEVO, &NUEVA)
        };
        let usado = cuando_se_creo(base.crear_pin_con_codigo(con).await.unwrap());
        assert_eq!(usado, None, "{que}");
        assert_eq!(prueba.foto_entera().await, antes, "{que}");
    };
    let sirve = async |quien: Quien, codigo: &Huella| {
        let sirve = base.codigo_de_pin_sirve(quien.bodega, quien.usuario, codigo);
        sirve.await.unwrap()
    };
    assert!(!sirve(QUIEN_A, &CODIGO).await);
    probar("no hay ninguno", QUIEN_A, &CODIGO).await;
    prueba.sembrar_codigo(QUIEN_A, &CODIGO, "1 hour").await;
    prueba.sembrar_codigo(QUIEN_B, &OTRO_CODIGO, "1 hour").await;
    let cruzada = Quien {
        usuario: DUENO_A,
        ..QUIEN_B
    };
    let nadie = Quien {
        bodega: Uuid::from_u128(0x404),
        ..QUIEN_A
    };
    for (que, quien, codigo) in [
        ("errado", QUIEN_A, [0xCC; 32]),
        ("el de B", QUIEN_A, OTRO_CODIGO),
        ("el de A en B", QUIEN_B, CODIGO),
        ("el del dueño para el vendedor", VENDEDOR, CODIGO),
        ("el dueño de A en la bodega B", cruzada, CODIGO),
    ] {
        assert!(!sirve(quien, &codigo).await, "{que}");
        probar(que, quien, &codigo).await;
    }
    assert!(!sirve(nadie, &CODIGO).await);
    prueba.sembrar_codigo(QUIEN_A, &CODIGO, "24 hours").await;
    assert!(!sirve(QUIEN_A, &CODIGO).await);
    probar("vencido", QUIEN_A, &CODIGO).await;

    prueba.sembrar_codigo(QUIEN_A, &CODIGO, "23 hours").await;
    prueba
        .sql(&format!(
            "UPDATE usuarios SET activo = false WHERE id = '{DUENO_A}'"
        ))
        .await;
    probar("de alguien que ya no está", QUIEN_A, &CODIGO).await;
    prueba
        .sql(&format!(
            "UPDATE usuarios SET activo = true WHERE id = '{DUENO_A}'"
        ))
        .await;

    assert!(sirve(QUIEN_A, &CODIGO).await);
    assert!(prueba.usa(&CODIGO).await.is_some());
    assert!(!sirve(QUIEN_A, &CODIGO).await);
    let otra_vez = [7; 32];
    let antes = prueba.foto_entera().await;
    let con = restablecer(en(QUIEN_A, 6), &CODIGO, PIN_HASH, &otra_vez);
    let usado = cuando_se_creo(base.crear_pin_con_codigo(con).await.unwrap());
    assert_eq!(usado, None);
    assert_eq!(prueba.foto_entera().await, antes, "ya usado");
}

/// Mirarlo no lo gasta ni escribe nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_03_mirar_un_codigo_no_lo_gasta(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_vendedor().await;
    prueba.sembrar_codigo(QUIEN_A, &CODIGO, "1 hour").await;
    let antes = prueba.foto_entera().await;
    for _ in 0..3 {
        assert!(prueba.sirve(&CODIGO).await);
        assert!(!prueba.sirve(&OTRO_CODIGO).await);
    }
    assert_eq!(prueba.foto_entera().await, antes);
}

// --- Los topes ---

/// Los de la persona quedan en cero, llenos o no; los demás siguen, y uno que nunca se contó no estorba.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_al_usarlo_sus_topes_quedan_en_cero(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_vendedor().await;
    prueba
        .sql(
            "INSERT INTO intentos_ingreso (clave, fallos, bloqueado_hasta)
             SELECT decode(repeat(clave, 32), 'hex'), array_fill(now(), ARRAY[cuantos]), hasta
               FROM (VALUES ('71', 10, now() + interval '1 day'), ('72', 3, NULL), ('73', 30, NULL),
                            ('74', 7, NULL), ('75', 10, now() + interval '1 day'))
                    AS v (clave, cuantos, hasta)",
        )
        .await;
    prueba.sembrar_codigo(QUIEN_A, &CODIGO, "1 hour").await;
    let topes = [[0x73; 32], [0x71; 32], [0x70; 32], [0x72; 32]];
    let con = Restablecer {
        topes: &topes,
        ..restablecer(en(QUIEN_A, 6), &CODIGO, PIN_NUEVO, &NUEVA)
    };
    let usado = prueba.base.crear_pin_con_codigo(con).await.unwrap();
    assert!(cuando_se_creo(usado).is_some());
    let cuentas = "SELECT concat_ws('|', encode(substr(clave, 1, 1), 'hex'), cardinality(fallos),
                                    bloqueado_hasta IS NOT NULL)
                     FROM intentos_ingreso WHERE cardinality(fallos) > 0 OR bloqueado_hasta IS NOT NULL
                    ORDER BY 1";
    assert_eq!(prueba.textos(cuentas).await, ["74|7|f", "75|10|t"]);
}

// --- Todo o nada ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_02_si_algo_falla_no_cambia_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_vendedor().await;
    prueba.plan("basico").await;
    prueba
        .abrir_a_mano(en(VENDEDOR, 1), 1, None, DIA, MINUTO)
        .await;
    prueba.sembrar_codigo(QUIEN_A, &CODIGO, "1 hour").await;
    let topes = [[0x71; 32]];
    prueba
        .sql(
            "INSERT INTO intentos_ingreso
             VALUES (decode(repeat('71', 32), 'hex'), ARRAY[now()], now() + interval '1 day')",
        )
        .await;
    for llena in ["bitacora", "intentos_ingreso"] {
        prueba.llenar(llena).await;
        let antes = prueba.foto_entera().await;
        let con = Restablecer {
            topes: &topes,
            ..restablecer(en(QUIEN_A, 6), &CODIGO, PIN_NUEVO, &NUEVA)
        };
        let usado = prueba.base.crear_pin_con_codigo(con).await;
        assert!(usado.is_err(), "{llena}: no avisó: {usado:?}");
        assert_eq!(prueba.foto_entera().await, antes, "{llena}");
        prueba
            .sql(&format!("ALTER TABLE {llena} DROP CONSTRAINT llena"))
            .await;
    }
    // Y con todo en su lugar, el mismo código sirve.
    assert!(prueba.usa(&CODIGO).await.is_some());
    assert_eq!(prueba.motivos(B).await, ["0b|-"]);
    assert!(prueba.base.sesion(&HUELLA_B).await.unwrap().is_some());
}

// --- Por qué se cerró ---

/// Que el número era de otra persona se dice aunque ya no esté activa; lo demás, como en la 013. Desde la
/// 023 un vendedor lee otra cosa en tres, y una más se dice siempre: que la bodega cambió de plan.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_10_numero_liberado_se_dice_aunque_ya_no_este_activo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_vendedor().await;
    let ahora = prueba.ahora().await;
    // Lo que lee el vendedor, lo que lee el dueño, y si al vendedor se le dice cuando ya no está.
    let motivos = [
        (
            1,
            "pin_restablecido",
            [Cierre::PinDeVendedor, Cierre::PinRestablecido],
            false,
        ),
        (
            2,
            "numero_liberado",
            [Cierre::BodegaLiberada, Cierre::NumeroLiberado],
            true,
        ),
        (3, "otro_celular", [Cierre::OtroCelular; 2], false),
        (4, "cerrado_por_el_dueno", [Cierre::Dueno; 2], false),
        (
            5,
            "cambio_de_plan",
            [Cierre::PlanSinVendedores, Cierre::CambioDePlan],
            true,
        ),
    ];
    for (n, motivo, [al_vendedor, al_dueno], _) in motivos {
        for (quien, n, dice) in [(VENDEDOR, n, al_vendedor), (QUIEN_A, n + 0x10, al_dueno)] {
            prueba.abrir_a_mano(en(quien, n), n, None, DIA, HORA).await;
            prueba.cerrar_en(n, motivo, ahora).await;
            let cierre = prueba.base.por_que_se_cerro(&[n; 32]).await.unwrap();
            assert_eq!(cierre, Some(dice), "{motivo}");
        }
    }
    prueba
        .sql("UPDATE usuarios SET activo = false WHERE rol = 'vendedor'")
        .await;
    for (n, motivo, [al_vendedor, al_dueno], siempre) in motivos {
        let cierre = prueba.base.por_que_se_cerro(&[n; 32]).await.unwrap();
        assert_eq!(cierre, siempre.then_some(al_vendedor), "{motivo}");
        let otro = prueba.base.por_que_se_cerro(&[n + 0x10; 32]).await;
        assert_eq!(otro.unwrap(), Some(al_dueno), "{motivo}");
    }
}
