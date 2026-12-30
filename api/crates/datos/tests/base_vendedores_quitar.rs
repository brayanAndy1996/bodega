//! Quitarle el acceso a un vendedor, devolvérselo y «Salir», contra PostgreSQL (spec 023, CA-6, CA-7, CA-12
//! y CA-14, en lo que no depende de la ruta). Los valores salen de «Quitar» y «Salir» de
//! `contrato/valores.md`. Lo que se vendió está en `base_vendedores_ventas.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::time::{Duration, Instant};

use comun::celulares::{DIA, HORA, entrar};
use comun::codigos::{CODIGO, OTRO_CODIGO, en};
use comun::vendedores::{
    COMO_MARIA, DE_MARIA, MARIA, PIDE_A, dar_codigo, listo, quitado, quitar, visto,
};
use comun::{A, B, HUELLA_A, HUELLA_B, PIN_HASH, Prueba, QUIEN_A, QUIEN_B, celular, preparar};
use datos::{Cierre, Quien};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use uuid::Uuid;

const JOSE: Uuid = Uuid::from_u128(0xA3);
const COMO_JOSE: Quien = Quien {
    usuario: JOSE,
    ..QUIEN_A
};

impl Prueba {
    /// María tiene dos celulares abiertos, uno que venció sin cerrarse y dos ya cerrados; en el 1 también
    /// entraron el dueño y José. Devuelve cuándo se cerraron los dos.
    async fn con_los_de_maria(&self) -> i64 {
        self.sembrar_con_maria().await;
        self.sembrar_persona(A, JOSE, "900000003", "vendedor").await;
        self.con_nombre(JOSE, "José").await;
        for (quien, n, celular, usado) in [
            (COMO_MARIA, 1, 1, HORA),
            (COMO_MARIA, 2, 2, 2 * HORA),
            (COMO_MARIA, 3, 3, 91 * DIA),
            (COMO_MARIA, 4, 1, 9 * DIA),
            (COMO_MARIA, 5, 4, 9 * DIA),
            (QUIEN_A, 6, 1, HORA),
            (COMO_JOSE, 7, 1, HORA),
        ] {
            self.abrir_a_mano(en(quien, celular), n, None, 100 * DIA, usado)
                .await;
        }
        let ahora = self.ahora().await;
        self.cerrar_en(4, "salir", ahora - 2 * DIA).await;
        self.cerrar_en(5, "otro_celular", ahora - 2 * DIA).await;
        ahora - 2 * DIA
    }
}

/// «Quitar», fila por fila.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_quitar_fila_por_fila(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let cerradas = prueba.con_los_de_maria().await;
    let base = &prueba.base;
    for (quien, codigo) in [
        (COMO_MARIA, CODIGO),
        (COMO_JOSE, OTRO_CODIGO),
        (QUIEN_A, CODIGO),
    ] {
        prueba.sembrar_codigo(quien, &codigo, "1 hour").await;
    }
    let antes = prueba.foto_entera().await;
    let desde = prueba.ahora().await;
    let maria = quitado(quitar(base, PIDE_A, MARIA).await);
    let hasta = prueba.ahora().await;

    // La persona: sin acceso, con su nombre, su número y su PIN.
    assert_eq!(visto(&maria), "a2|María|900000002|sin acceso|no|sí");
    assert_eq!(
        prueba.vendedores_guardados(A).await,
        ["a2|María|900000002|f|f|t", "a3|José|900000003|t|f|t"]
    );
    assert_eq!(prueba.hash_de(COMO_MARIA).await, PIN_HASH);
    // Sus sesiones, también la vencida; las del dueño y de José en ese mismo celular siguen, y nadie les
    // quitó el acceso.
    assert_eq!(
        prueba.como_quedaron().await,
        [
            "01|retirado|t|t",
            "02|retirado|t|t",
            "03|retirado|t|t",
            "04|salir|t|t",
            "05|otro_celular|t|t",
            "06|-|f|t",
            "07|-|f|t",
            "0a|-|f|t",
        ]
    );
    assert_eq!(prueba.motivos(B).await, ["0b|-"]);
    for n in [1, 2, 3] {
        let cerro = prueba.hora_de(n, "cerrada_en").await;
        assert!((desde..=hasta).contains(&cerro), "{n}");
    }
    for n in [4, 5] {
        assert_eq!(prueba.hora_de(n, "cerrada_en").await, cerradas, "{n}");
    }
    for n in 1..=5 {
        let apartada = prueba.hora_de(n, "apartada_en").await;
        assert!((desde..=hasta).contains(&apartada), "{n}");
    }
    // Su código y no los otros; y una fila en la bitácora.
    assert_eq!(prueba.codigos_guardados().await, ["a|a1|c0", "a|a3|c1"]);
    let anotado = [format!("a1|0d|vendedor_quitado|{MARIA}")];
    assert_eq!(prueba.anotado_en(A).await, anotado);
    // Nada más: su persona, sus cinco sesiones con cuándo se le quitó, el código y esa fila.
    let despues = prueba.foto_entera().await;
    let nuevas = despues.iter().filter(|fila| !antes.contains(fila));
    let nuevas: Vec<&str> = nuevas
        .map(|f| f.split([' ', '{', '(']).next().unwrap())
        .collect();
    let mut deben = vec!["apartada"; 5];
    deben.extend(["bitacora", "sesiones", "sesiones", "sesiones", "usuarios"]);
    let mut nuevas = nuevas;
    nuevas.sort_unstable();
    assert_eq!(nuevas, deben);

    // Ninguno de sus tokens sirve, y dicen por qué. El de otro cierre, no: ella ya no está.
    for n in 1..=5 {
        assert_eq!(base.sesion(&[n; 32]).await.unwrap(), None, "{n}");
        let dice = base.por_que_se_cerro(&[n; 32]).await.unwrap();
        assert_eq!(dice, (n <= 3).then_some(Cierre::Retirado), "{n}");
    }
    for (n, quien) in [(6, QUIEN_A), (7, COMO_JOSE)] {
        assert_eq!(base.sesion(&[n; 32]).await.unwrap(), Some(en(quien, 1)));
    }
    // Ni con el PIN ni con el código: para el servidor ese número no tiene cuenta.
    assert!(base.cuenta(&celular(DE_MARIA)).await.unwrap().is_none());
    let entro = entrar(base, en(COMO_MARIA, 1), PIN_HASH, &[9; 32]).await;
    assert!(!entro.unwrap());
    let sirve = base.codigo_de_pin_sirve(A, MARIA, &CODIGO).await;
    assert!(!sirve.unwrap());
}

/// «Quitarla otra vez: 200, sin cambios».
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_quitarla_otra_vez_no_cambia_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.con_los_de_maria().await;
    let primera = quitado(quitar(&prueba.base, PIDE_A, MARIA).await);
    let antes = prueba.foto_entera().await;
    let segunda = quitado(quitar(&prueba.base, PIDE_A, MARIA).await);
    assert!(segunda == primera, "respondió otra cosa");
    assert_eq!(prueba.foto_entera().await, antes);
}

/// Todo o nada: sin poder anotarlo, sigue como estaba.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_sin_su_fila_no_se_quita_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.con_los_de_maria().await;
    prueba.sembrar_codigo(COMO_MARIA, &CODIGO, "1 hour").await;
    prueba.llenar("bitacora").await;
    let antes = prueba.foto_entera().await;
    let quitada = prueba.base.quitar_vendedor(PIDE_A, MARIA).await;
    assert!(quitada.is_err(), "no avisó");
    assert_eq!(prueba.foto_entera().await, antes);
}

/// Al devolverle el acceso no revive ninguna sesión, ni la que venció sin cerrarse. Lo que quedó dicho al
/// quitarla se queda: la hora es la de entonces.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_devolverle_el_acceso_no_revive_ninguna_sesion(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.con_los_de_maria().await;
    let base = &prueba.base;
    quitado(quitar(base, PIDE_A, MARIA).await);
    let quedaron = prueba.como_quedaron().await;
    let horas = prueba.textos(HORAS).await;
    listo(dar_codigo(base, PIDE_A, MARIA, &CODIGO).await);
    assert_eq!(prueba.como_quedaron().await, quedaron);
    assert_eq!(prueba.textos(HORAS).await, horas);
    for n in 1..=5 {
        assert_eq!(base.sesion(&[n; 32]).await.unwrap(), None, "{n}");
        // Entrega lo que tenga, y va marcado.
        let entrega = base.entrega(&[n; 32]).await.unwrap();
        // La 3 lleva 91 días sin usarse.
        assert_eq!(entrega.is_some(), n != 3, "{n}");
        assert!(entrega.is_none_or(|e| e.apartado.is_some() && !e.abierta()));
    }
    let dice = base.por_que_se_cerro(&[1; 32]).await.unwrap();
    assert_eq!(dice, Some(Cierre::Retirado));

    // Vuelve a entrar: esa sesión es nueva, y no está apartada.
    let quien = en(COMO_MARIA, 1);
    assert!(entrar(base, quien, PIN_HASH, &[9; 32]).await.unwrap());
    assert_eq!(base.sesion(&[9; 32]).await.unwrap(), Some(quien));
    let entrega = base.entrega(&[9; 32]).await.unwrap().unwrap();
    assert_eq!(entrega.apartado, None);
    // Quitarla de nuevo cierra solo esa, y las de antes conservan cuándo fue la primera vez.
    quitado(quitar(base, PIDE_A, MARIA).await);
    let mut otra_vez = prueba.textos(HORAS).await;
    otra_vez.retain(|fila| !fila.starts_with("09"));
    let mut antes = horas;
    antes.retain(|fila| !fila.starts_with("09"));
    assert_eq!(otra_vez, antes);
    assert_eq!(base.sesion(&[9; 32]).await.unwrap(), None);
}

/// Cuándo se cerró y cuándo se apartó cada sesión.
const HORAS: &str = "SELECT concat_ws(' ', encode(substr(huella, 1, 1), 'hex'), motivo_cierre,
                                      cerrada_en, 'apartada', apartada_en)
                       FROM sesiones ORDER BY 1";

// --- CA-12: salir ---

/// «Salir» cierra todas las sesiones abiertas de ese celular en esa bodega, de quien sean, con una sola
/// fila de quien salió. Las demás, y las ya cerradas, siguen igual; a nadie se le quita el acceso.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_salir_cierra_todas_las_de_ese_celular(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let cerradas = prueba.con_los_de_maria().await;
    let base = &prueba.base;
    // Otra del dueño en el 1, de un ingreso cuya respuesta se perdió; y en B, el mismo celular.
    prueba
        .abrir_a_mano(en(QUIEN_A, 1), 8, None, DIA, HORA)
        .await;
    prueba
        .abrir_a_mano(en(QUIEN_B, 1), 9, None, DIA, HORA)
        .await;
    let desde = prueba.ahora().await;
    base.salir_del_celular(en(QUIEN_A, 1)).await.unwrap();
    let hasta = prueba.ahora().await;
    assert_eq!(
        prueba.como_quedaron().await,
        [
            "01|salir|f|t",
            "02|-|f|t",
            "03|-|f|t",
            "04|salir|f|t",
            "05|otro_celular|f|t",
            "06|salir|f|t",
            "07|salir|f|t",
            "08|salir|f|t",
            "0a|-|f|t",
        ]
    );
    for n in [1, 6, 7, 8] {
        let cerro = prueba.hora_de(n, "cerrada_en").await;
        assert!((desde..=hasta).contains(&cerro), "{n}");
        assert_eq!(base.sesion(&[n; 32]).await.unwrap(), None);
        assert_eq!(base.por_que_se_cerro(&[n; 32]).await.unwrap(), None);
    }
    assert_eq!(prueba.hora_de(4, "cerrada_en").await, cerradas);
    assert_eq!(prueba.motivos(B).await, ["09|-", "0b|-"]);
    assert_eq!(prueba.anotado_en(A).await, ["a1|d1|salida|-"]);
    assert_eq!(prueba.anotado_en(B).await, Vec::<String>::new());
    // El celular deja su lugar: quedan el de siempre y el 2.
    let lista = base.celulares(QUIEN_A, &HUELLA_A).await.unwrap();
    assert_eq!(lista.celulares.len(), 2);

    // Otra vez no hay nada que cerrar, y no se anota nada.
    let antes = prueba.foto_entera().await;
    base.salir_del_celular(en(QUIEN_A, 1)).await.unwrap();
    assert_eq!(prueba.foto_entera().await, antes);
    // Quien sale también puede ser un vendedor, y la fila es suya.
    base.salir_del_celular(en(COMO_MARIA, 2)).await.unwrap();
    let anotado = ["a1|d1|salida|-", "a2|d2|salida|-"];
    assert_eq!(prueba.anotado_en(A).await, anotado);
}

/// En el celular 3 solo queda una sesión de María que venció sin cerrarse: «Salir» también la cierra, y como
/// cerró una, lo anota.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_salir_cierra_tambien_la_vencida(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.con_los_de_maria().await;
    let base = &prueba.base;
    assert_eq!(base.sesion(&[3; 32]).await.unwrap(), None);
    for _ in 0..2 {
        base.salir_del_celular(en(COMO_MARIA, 3)).await.unwrap();
        let abiertas = format!("bodega_id = '{A}' AND cerrada_en IS NULL");
        let quedan = ["01", "02", "06", "07", "0a"];
        assert_eq!(prueba.sesiones(&abiertas).await, quedan);
        assert_eq!(prueba.como_quedaron().await[2], "03|salir|f|t");
        // La segunda vez no cierra ninguna, y no hay otra fila.
        assert_eq!(prueba.anotado_en(A).await, ["a2|d3|salida|-"]);
    }
}

/// Descartar un ingreso tardío cierra solo esa sesión, aunque en el celular haya otras. Pasa desde la 002:
/// esta prueba cuida que «Salir» no lo cambie.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_descartar_un_ingreso_cierra_solo_el_suyo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.con_los_de_maria().await;
    prueba.base.cerrar_sesion(&[6; 32], "salir").await.unwrap();
    let abiertas = format!("bodega_id = '{A}' AND cerrada_en IS NULL");
    let quedan = ["01", "02", "03", "07", "0a"];
    assert_eq!(prueba.sesiones(&abiertas).await, quedan);
}

/// Si no se puede anotar, no se cierra ninguna.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_sin_su_fila_no_se_cierra_ninguna(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.con_los_de_maria().await;
    prueba.llenar("bitacora").await;
    let antes = prueba.foto_entera().await;
    let salir = prueba.base.salir_del_celular(en(QUIEN_A, 1)).await;
    assert!(salir.is_err(), "no avisó");
    assert_eq!(prueba.foto_entera().await, antes);
    assert!(prueba.base.sesion(&HUELLA_B).await.unwrap().is_some());
}

// --- CA-14 ---

/// Con 11 000 sesiones de María, quitarla toma medio segundo o menos. Se mide la operación y no un tropiezo
/// de la máquina: vale la mejor de hasta diez, y por su nombre `nextest` la corre sola.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn pesada_ca_14_con_once_mil_sesiones_quitar_toma_medio_segundo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_maria().await;
    let medio_segundo = Duration::from_millis(500);
    let mut mejor = Duration::MAX;
    for _ in 0..10 {
        prueba
            .sql(&format!(
                "DELETE FROM sesiones WHERE usuario_id = '{MARIA}';
                 UPDATE usuarios SET activo = true WHERE id = '{MARIA}';
                 INSERT INTO sesiones (bodega_id, usuario_id, dispositivo, huella, creada_en, usada_en,
                                       cerrada_en, motivo_cierre)
                 SELECT '{A}', '{MARIA}', gen_random_uuid(), sha256(n::text::bytea), hora, hora,
                        CASE WHEN n % 2 = 0 THEN hora END, CASE WHEN n % 2 = 0 THEN 'salir' END
                   FROM generate_series(1, 11000) n,
                        LATERAL (SELECT now() - n * interval '10 minutes' AS hora) h;
                 ANALYZE sesiones"
            ))
            .await;
        let inicio = Instant::now();
        let sale = quitar(&prueba.base, PIDE_A, MARIA).await;
        mejor = mejor.min(inicio.elapsed());
        quitado(sale);
        let quedan = format!(
            "SELECT concat_ws(' ', count(*), count(*) FILTER (WHERE cerrada_en IS NULL),
                              count(*) FILTER (WHERE apartada_en IS NULL),
                              count(*) FILTER (WHERE motivo_cierre = 'retirado'))
               FROM sesiones WHERE usuario_id = '{MARIA}'"
        );
        assert_eq!(prueba.texto(&quedan).await, "11000 0 0 5500");
        if mejor <= medio_segundo {
            break;
        }
    }
    assert!(mejor <= medio_segundo, "quitar: {mejor:?}");
}
