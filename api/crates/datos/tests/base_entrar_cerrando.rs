//! Entrar cerrando los demás celulares, contra PostgreSQL (spec 021, CA-8 y CA-9; ADR 0015). Los valores
//! salen de `contrato/valores.md`, «Entrar cerrando los demás».
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::time::Duration;

use comun::celulares::{DIA, HORA, MINUTO};
use comun::codigos::{CODIGO, VENDEDOR, cerrando, en};
use comun::panel::poner_plan;
use comun::{
    A, B, CELULAR_A, HUELLA_A, PIN_HASH, PIN_NUEVO, Prueba, QUIEN_A, celular, en_ese_orden,
    preparar,
};
use datos::{Apertura, Base, Cerrado, Cierre, Entrada, NuevoPin, Quien, motivo};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use tokio::task::JoinSet;
use uuid::Uuid;

/// La persona que ya no está en A.
const RETIRADO: Quien = Quien {
    usuario: Uuid::from_u128(0xA3),
    ..QUIEN_A
};

const DE_A: &str = "bodega_id = '00000000-0000-0000-0000-00000000000a'";

impl Prueba {
    /// En el celular `n`, con la huella `[n; 32]`, cerrando los demás.
    async fn entra_cerrando(&self, quien: Quien, n: u8) -> Apertura {
        let huella = [n; 32];
        let entrada = cerrando(en(quien, n), &huella);
        self.base.abrir_sesion(entrada).await.unwrap()
    }

    /// La primera huella de cada sesión de A apartada.
    async fn apartadas(&self) -> Vec<String> {
        self.sesiones(&format!("{DE_A} AND apartada_en IS NOT NULL"))
            .await
    }

    /// El vendedor en los celulares del 1 al `cuantos`. La sesión de siempre del dueño se borra.
    async fn llenar_con_el_vendedor(&self, cuantos: u8) {
        self.sql(&format!("DELETE FROM sesiones WHERE {DE_A}"))
            .await;
        for n in 1..=cuantos {
            self.abrir_a_mano(en(VENDEDOR, n), n, None, DIA, HORA).await;
        }
    }
}

// --- CA-9 ---

/// De cualquier persona, menos el suyo. Se cierra también lo que no contaba como abierto, sin decirlo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_cierra_los_de_toda_la_bodega_y_dice_cuantos(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_vendedor().await;
    prueba
        .sembrar_persona(A, RETIRADO.usuario, "900000003", "vendedor")
        .await;
    for (quien, n, celular, usado) in [
        // El 1: abierto, con tres sesiones de dos personas; una ya se cerró.
        (QUIEN_A, 1, 1, HORA),
        (VENDEDOR, 2, 1, 2 * HORA),
        (QUIEN_A, 3, 1, 9 * DIA),
        // El 2: abierto, solo del vendedor.
        (VENDEDOR, 4, 2, 3 * HORA),
        // El 3: una vencida. El 4: de alguien que ya no está. El 5: ya cerrado.
        (QUIEN_A, 5, 3, 91 * DIA),
        (RETIRADO, 6, 4, HORA),
        (VENDEDOR, 7, 5, HORA),
        // El 6 es en el que entra: tiene una del dueño y otra del vendedor.
        (QUIEN_A, 8, 6, HORA),
        (VENDEDOR, 9, 6, HORA),
    ] {
        prueba
            .abrir_a_mano(en(quien, celular), n, None, 100 * DIA, usado)
            .await;
    }
    let ahora = prueba.ahora().await;
    prueba.cerrar_en(3, "salir", ahora - DIA).await;
    prueba.cerrar_en(7, "salir", ahora - DIA).await;
    prueba
        .sql("UPDATE usuarios SET activo = false WHERE celular = '900000003'")
        .await;
    prueba.sembrar_codigo(QUIEN_A, &CODIGO, "1 hour").await;

    let huella = [0x16; 32];
    let entrada = cerrando(en(QUIEN_A, 6), &huella);
    let abierta = prueba.base.abrir_sesion(entrada).await.unwrap();
    // El de siempre, el 1 y el 2.
    assert_eq!(abierta, Apertura::Abierta { cerrados: 3 });
    let motivos = [
        "01|cerrado_por_el_dueno",
        "02|cerrado_por_el_dueno",
        "03|salir",
        "04|cerrado_por_el_dueno",
        "05|cerrado_por_el_dueno",
        "06|cerrado_por_el_dueno",
        "07|salir",
        "08|-",
        "09|-",
        "0a|cerrado_por_el_dueno",
        "16|-",
    ];
    assert_eq!(prueba.motivos(A).await, motivos);
    assert_eq!(prueba.motivos(B).await, ["0b|-"]);
    // Se aparta todo lo que tuvo cada celular que se cerró, también lo que ya estaba cerrado (014).
    let apartadas = ["01", "02", "03", "04", "05", "06", "0a"];
    assert_eq!(prueba.apartadas().await, apartadas);

    // Una fila por celular que estaba abierto, y el ingreso al final.
    let anotado = prueba.anotado_en(A).await;
    let (ingreso, cierres) = anotado.split_last().unwrap();
    assert_eq!(ingreso, "a1|d6|ingreso|-");
    let mut cierres: Vec<_> = cierres
        .iter()
        .map(|fila| {
            let sesion = fila.strip_prefix("a1|d6|celular_cerrado|").expect(fila);
            // Qué celular dice, con cualquiera de sus sesiones.
            match sesion {
                "01" | "02" | "03" => 1,
                "04" => 2,
                "0a" => 0,
                otra => panic!("se anotó {otra}, que no estaba abierto"),
            }
        })
        .collect();
    cierres.sort_unstable();
    assert_eq!(cierres, [0, 1, 2]);

    // Los cerrados siguen siendo conocidos, entregan lo que vendieron y saben por qué. El código sigue.
    let numero = celular(CELULAR_A);
    for n in [1, 0xA] {
        let base = &prueba.base;
        assert!(base.sesion(&[n; 32]).await.unwrap().is_none());
        let dice = base.por_que_se_cerro(&[n; 32]).await.unwrap();
        assert_eq!(dice, Some(Cierre::Dueno), "{n:x}");
        let conocido = base.celular_conocido(&numero, &[n; 32]).await.unwrap();
        assert!(conocido.is_some(), "{n:x}");
        let entrega = base.entrega(&[n; 32]).await.unwrap().unwrap();
        assert!(entrega.apartado.is_some(), "{n:x}");
    }
    assert_eq!(prueba.codigos_guardados().await, ["a|a1|c0"]);

    // Se perdió la respuesta: repetirlo entra y ya no hay a quién cerrar.
    let huella = [0x26; 32];
    let entrada = cerrando(en(QUIEN_A, 6), &huella);
    let repetida = prueba.base.abrir_sesion(entrada).await.unwrap();
    assert_eq!(repetida, Apertura::Abierta { cerrados: 0 });
    assert_eq!(prueba.motivos(A).await[..11], motivos);
    assert_eq!(prueba.anotado_en(A).await[4..], ["a1|d6|ingreso|-"]);
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_con_la_bodega_llena_o_con_de_mas_entra(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_vendedor().await;
    for cuantos in [0, 1, 5, 7] {
        prueba.llenar_con_el_vendedor(cuantos).await;
        let abierta = prueba.entra_cerrando(QUIEN_A, 9).await;
        let cerrados = u32::from(cuantos);
        assert_eq!(abierta, Apertura::Abierta { cerrados }, "{cuantos}");
        assert_eq!(prueba.celulares_sin_cerrar().await, ["d9"], "{cuantos}");
    }
}

/// Manda sobre `cerrar`: da lo mismo cuál se elija, también el propio o uno que no existe.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_manda_sobre_cerrar_uno(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_vendedor().await;
    for cual in [Some(3), Some(9), None] {
        prueba.llenar_con_el_vendedor(5).await;
        prueba
            .abrir_a_mano(en(QUIEN_A, 9), 8, None, DIA, HORA)
            .await;
        // El 9 es el celular en que entra, que ya tenía una sesión.
        let elegida = match cual {
            Some(3) => prueba.sesion_de(&[3; 32]).await,
            Some(_) => prueba.sesion_de(&[8; 32]).await,
            None => Uuid::from_u128(0x404),
        };
        let huella = [9; 32];
        let entrada = Entrada {
            cerrar: Some(elegida),
            ..cerrando(en(QUIEN_A, 9), &huella)
        };
        let abierta = prueba.base.abrir_sesion(entrada).await.unwrap();
        assert_eq!(abierta, Apertura::Abierta { cerrados: 5 }, "{cual:?}");
        let abiertas = format!("{DE_A} AND cerrada_en IS NULL");
        assert_eq!(prueba.sesiones(&abiertas).await, ["08", "09"], "{cual:?}");
    }
    // Uno que ya había salido solo: no se le quita el acceso, aunque sea el elegido.
    prueba.llenar_con_el_vendedor(2).await;
    prueba.base.cerrar_sesion(&[1; 32], "salir").await.unwrap();
    let huella = [9; 32];
    let entrada = Entrada {
        cerrar: Some(prueba.sesion_de(&[1; 32]).await),
        ..cerrando(en(QUIEN_A, 9), &huella)
    };
    let abierta = prueba.base.abrir_sesion(entrada).await.unwrap();
    assert_eq!(abierta, Apertura::Abierta { cerrados: 1 });
    let motivos = ["01|salir", "02|cerrado_por_el_dueno", "09|-"];
    assert_eq!(prueba.motivos(A).await, motivos);
    assert_eq!(prueba.apartadas().await, ["02"]);
}

/// Va antes de mirar el plan: en Básico salen con el motivo del dueño, y se cuentan.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_en_basico_tambien_los_cierra_el_dueno(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_vendedor().await;
    prueba.llenar_con_el_vendedor(2).await;
    prueba.sql(&poner_plan("basico", None)).await;
    let abierta = prueba.entra_cerrando(QUIEN_A, 9).await;
    assert_eq!(abierta, Apertura::Abierta { cerrados: 2 });
    let motivos = ["01|cerrado_por_el_dueno", "02|cerrado_por_el_dueno", "09|-"];
    assert_eq!(prueba.motivos(A).await, motivos);
    assert_eq!(prueba.apartadas().await, ["01", "02"]);
}

/// Con un PIN que no es, o de alguien que ya no está, no se cierra ninguno.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_con_el_pin_errado_no_cierra_ninguno(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_vendedor().await;
    prueba
        .abrir_a_mano(en(VENDEDOR, 1), 1, None, DIA, HORA)
        .await;
    let huella = [9; 32];
    for (plan, pin, activo) in [
        ("negocio", PIN_NUEVO, true),
        ("negocio", PIN_HASH, false),
        ("basico", PIN_NUEVO, true),
        ("basico", PIN_HASH, false),
    ] {
        prueba.sql(&poner_plan(plan, None)).await;
        prueba
            .sql(&format!(
                "UPDATE usuarios SET activo = {activo} WHERE rol = 'dueno' AND {DE_A}"
            ))
            .await;
        let antes = prueba.foto_entera().await;
        let entrada = Entrada {
            pin_hash: pin,
            ..cerrando(en(QUIEN_A, 9), &huella)
        };
        let abierta = prueba.base.abrir_sesion(entrada).await.unwrap();
        assert_eq!(abierta, Apertura::NoEntra, "{plan} {activo}");
        assert_eq!(prueba.foto_entera().await, antes, "{plan} {activo}");
    }
}

/// Si lo manda un vendedor, entra como siempre: no cierra ninguno, y con la bodega llena no entra.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_un_vendedor_no_cierra_ninguno(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_vendedor().await;
    prueba
        .abrir_a_mano(en(QUIEN_A, 1), 1, None, DIA, HORA)
        .await;
    let abierta = prueba.entra_cerrando(VENDEDOR, 2).await;
    assert_eq!(abierta, Apertura::Abierta { cerrados: 0 });
    assert_eq!(prueba.motivos(A).await, ["01|-", "02|-", "0a|-"]);
    assert_eq!(prueba.anotado_en(A).await, ["a2|d2|ingreso|-"]);

    for n in [3, 4] {
        prueba
            .abrir_a_mano(en(QUIEN_A, n), n, None, DIA, HORA)
            .await;
    }
    let antes = prueba.foto_entera().await;
    let llena = prueba.entra_cerrando(VENDEDOR, 5).await;
    assert_eq!(llena, Apertura::Llena(vec![]));
    assert_eq!(prueba.foto_entera().await, antes);

    // En Básico saca a los demás el plan, no él: sin contarlos, sin fila y sin apartarlos.
    prueba.sql(&poner_plan("basico", None)).await;
    let abierta = prueba.entra_cerrando(VENDEDOR, 6).await;
    assert_eq!(abierta, Apertura::Abierta { cerrados: 0 });
    let motivos = [
        "01|otro_celular",
        "02|otro_celular",
        "03|otro_celular",
        "04|otro_celular",
        "06|-",
        "0a|otro_celular",
    ];
    assert_eq!(prueba.motivos(A).await, motivos);
    assert_eq!(prueba.apartadas().await, Vec::<String>::new());
    let anotado = ["a2|d2|ingreso|-", "a2|d6|ingreso|-"];
    assert_eq!(prueba.anotado_en(A).await, anotado);
}

/// Cerrar y entrar pasan juntos: sin poder anotar, no se cierra ninguno.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_si_algo_falla_no_cierra_ninguno(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_vendedor().await;
    prueba
        .abrir_a_mano(en(VENDEDOR, 1), 1, None, DIA, HORA)
        .await;
    // Solo falla el ingreso, que va después de los cierres.
    prueba
        .sql(
            "ALTER TABLE bitacora ADD CONSTRAINT sin_ingreso CHECK (accion <> 'ingreso') NOT VALID",
        )
        .await;
    let antes = prueba.foto_entera().await;
    let huella = [9; 32];
    let entrada = cerrando(en(QUIEN_A, 9), &huella);
    let abierta = prueba.base.abrir_sesion(entrada).await;
    assert!(abierta.is_err(), "no avisó: {abierta:?}");
    assert_eq!(prueba.foto_entera().await, antes);
}

/// Dos celulares del dueño que entran cerrando los demás a la vez: queda el último.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_dos_a_la_vez_dejan_el_ultimo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_vendedor().await;
    prueba.llenar_con_el_vendedor(3).await;
    let salen = en_ese_orden(&prueba, A, [8, 9], |base, n| async move {
        let huella = [n; 32];
        let entrada = cerrando(en(QUIEN_A, n), &huella);
        let abierta = base.abrir_sesion(entrada).await;
        abierta.map_err(|error| motivo(&error))
    })
    .await;
    let esperadas = [3, 1].map(|cerrados| Ok(Apertura::Abierta { cerrados }));
    assert_eq!(salen, esperadas);
    assert_eq!(prueba.celulares_sin_cerrar().await, ["d9"]);
}

// --- CA-8 ---

/// El celular robado, abierto con la cuenta del dueño: mira la lista y cierra a todos los demás, una y
/// otra vez, hasta que lo saquen. Da cuántas veces pidió cerrar.
async fn robar(base: Base) -> Result<u32, String> {
    let ladron = en(QUIEN_A, 1);
    let mut veces = 0;
    loop {
        let lista = base.celulares(ladron, &[1; 32]).await;
        let lista = lista.map_err(|error| motivo(&error))?;
        let otros = lista.celulares.iter().filter(|c| !c.este).map(|c| c.id);
        // Uno que no existe, para enterarse de que lo sacaron aunque no haya otros.
        for cual in otros.chain([Uuid::nil()]) {
            veces += 1;
            let cerrado = base.cerrar_celular(ladron, &[1; 32], cual).await;
            if cerrado.map_err(|error| motivo(&error))? == Cerrado::SesionCerrada {
                return Ok(veces);
            }
        }
    }
}

/// Cien rondas: el dueño entra una vez, sigue adentro y cambia su PIN, con el ladrón cerrando sin parar
/// de a tres pedidos.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_el_celular_robado_no_saca_al_dueno(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_vendedor().await;
    let base = &prueba.base;
    let plazo = Duration::from_secs(30);
    for ronda in 0..100 {
        prueba
            .sql(&format!(
                "DELETE FROM sesiones WHERE {DE_A};
                 UPDATE usuarios SET pin_hash = '{PIN_HASH}' WHERE {DE_A}"
            ))
            .await;
        prueba
            .abrir_a_mano(en(QUIEN_A, 1), 1, None, DIA, MINUTO)
            .await;
        prueba
            .abrir_a_mano(en(QUIEN_A, 2), 2, None, DIA, MINUTO)
            .await;
        let mut ladrones = JoinSet::new();
        for _ in 0..3 {
            ladrones.spawn(robar(base.clone()));
        }
        // Que el ladrón ya esté cerrando: el otro celular del dueño tiene que haber salido.
        let salio = async {
            while base.sesion(&[2; 32]).await.unwrap().is_some() {
                tokio::task::yield_now().await;
            }
        };
        tokio::time::timeout(plazo, salio)
            .await
            .expect("nadie cerró");

        let abierta = prueba.entra_cerrando(QUIEN_A, 9).await;
        let esperada = Apertura::Abierta { cerrados: 1 };
        assert_eq!(abierta, esperada, "ronda {ronda}");
        let sigue = base.sesion(&[9; 32]).await.unwrap();
        assert!(sigue.is_some(), "ronda {ronda}: lo sacaron");
        let cambio = NuevoPin {
            quien: en(QUIEN_A, 9),
            sesion: &[9; 32],
            anterior: PIN_HASH,
            nuevo: PIN_NUEVO,
        };
        let cambiado = base.cambiar_pin(cambio).await.unwrap();
        assert!(cambiado, "ronda {ronda}: no pudo cambiar su PIN");

        let todos = tokio::time::timeout(plazo, ladrones.join_all()).await;
        for ladron in todos.expect("el ladrón sigue adentro") {
            assert!(ladron.is_ok(), "ronda {ronda}: {ladron:?}");
        }
        assert_eq!(prueba.celulares_sin_cerrar().await, ["d9"], "ronda {ronda}");
    }
    assert!(base.sesion(&HUELLA_A).await.unwrap().is_none());
}
