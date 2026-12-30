//! Quién puede guardar, mirado con el candado ya tomado: `Base::escribir_como`, contra PostgreSQL (spec 023,
//! CA-8 y CA-14, en lo que no depende de la ruta; ADR 0017). Los valores salen de «Al guardar» y «Permisos»
//! de `contrato/valores.md`. Lo que pasa a la vez está en `base_vendedores_carreras.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::celulares::{DIA, HORA};
use comun::clientes::{CARMEN, crear_en};
use comun::codigos::{en, liberar};
use comun::vendedores::{COMO_MARIA, MARIA, PIDE_A, quitado, quitar};
use comun::{A, B, DUENO_B, QUIEN_A, QUIEN_B, a_la_vez, preparar, sin_permiso};
use datos::{Base, Cierre, NoPuede, Puede, Quien, es_solo_ver, motivo, ya_no_puede};
use sqlx::AssertSqlSafe;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use uuid::Uuid;

/// Empieza a guardar y no guarda nada: solo dice si podía.
async fn puede(base: &Base, quien: Quien, puede: Puede) -> Result<(), NoPuede> {
    match base.escribir_como(quien, puede).await {
        Ok(_) => Ok(()),
        Err(error) => {
            // No es una falla ni «Solo ver», y su texto no dice de quién se trata.
            assert!(!es_solo_ver(&error));
            let texto = format!("{} {error} {error:?}", motivo(&error));
            for dato in ["María", "9000000", &quien.usuario.to_string()] {
                assert!(!texto.contains(dato), "{texto}");
            }
            Err(ya_no_puede(&error).unwrap_or_else(|| panic!("falló: {texto}")))
        }
    }
}

/// El dueño puede todo; un vendedor, lo de cualquiera. Quien no tiene acceso, nada, y eso va antes que no
/// ser el dueño.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_quien_puede_guardar(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_maria().await;
    let base = &prueba.base;
    let de_nadie = Quien {
        usuario: Uuid::from_u128(0x404),
        ..QUIEN_A
    };
    // El dueño de B con la bodega A.
    let de_otra = Quien {
        usuario: DUENO_B,
        ..QUIEN_A
    };
    let sin_acceso = Err(NoPuede::SinAcceso(None));
    for (que, quien, cualquiera, solo_dueno) in [
        ("el dueño", QUIEN_A, Ok(()), Ok(())),
        ("el de B", QUIEN_B, Ok(()), Ok(())),
        ("María", COMO_MARIA, Ok(()), Err(NoPuede::NoEsDueno)),
        ("nadie", de_nadie, sin_acceso, sin_acceso),
        ("el de otra", de_otra, sin_acceso, sin_acceso),
    ] {
        assert_eq!(
            puede(base, quien, Puede::Cualquiera).await,
            cualquiera,
            "{que}"
        );
        assert_eq!(puede(base, quien, Puede::Dueno).await, solo_dueno, "{que}");
    }
    for por_plan in [false, true] {
        prueba.sin_acceso_a_mano(MARIA, por_plan).await;
        for cual in [Puede::Cualquiera, Puede::Dueno] {
            assert_eq!(puede(base, COMO_MARIA, cual).await, sin_acceso);
        }
    }
    // Y si puede, es una escritura como cualquiera: tiene el candado y se confirma.
    let mut escritura = base.escribir_como(QUIEN_A, Puede::Dueno).await.unwrap();
    assert_eq!(escritura.bodega().await.unwrap().unwrap().version, 1);
    crear_en(&mut escritura, QUIEN_A, CARMEN).await.unwrap();
    escritura.confirmar().await.unwrap();
    assert_eq!(prueba.clientes().await.len(), 1);
    // «Solo ver» se dice al confirmar, como siempre.
    prueba.vencer(A, prueba.ahora().await - HORA).await;
    let escritura = base.escribir_como(QUIEN_A, Puede::Dueno).await.unwrap();
    let error = escritura.confirmar().await.unwrap_err();
    assert!(es_solo_ver(&error));
    assert_eq!(ya_no_puede(&error), None);
    assert_eq!(ya_no_puede(&datos::Error::RowNotFound), None);
}

/// El motivo es el de la última sesión que tuvo esa persona en ese celular.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_el_motivo_es_el_de_su_ultima_sesion_ahi(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_maria().await;
    let base = &prueba.base;
    let ahora = prueba.ahora().await;
    // En el 1 salió, volvió a entrar y ahí la quitaron; en el 2, al revés; en el 3 la última es del dueño;
    // en el 4 bajó el plan; en el 5 nunca entró. La hora de cierre no cuenta: en el 2 va al revés.
    for (quien, n, celular, entro, cierre) in [
        (COMO_MARIA, 1, 1, 9 * DIA, "salir"),
        (COMO_MARIA, 2, 1, 5 * DIA, "retirado"),
        (COMO_MARIA, 3, 2, 9 * DIA, "retirado"),
        (COMO_MARIA, 4, 2, 5 * DIA, "salir"),
        (COMO_MARIA, 5, 3, 9 * DIA, "retirado"),
        (QUIEN_A, 6, 3, 5 * DIA, "cambio_de_plan"),
        (COMO_MARIA, 7, 4, 9 * DIA, "cambio_de_plan"),
    ] {
        prueba
            .abrir_a_mano(en(quien, celular), n, None, entro, 4 * DIA)
            .await;
        prueba
            .cerrar_en(n, cierre, ahora - i64::from(n) * HORA)
            .await;
    }
    prueba.sin_acceso_a_mano(MARIA, false).await;
    for (celular, dice) in [
        (1, Some(Cierre::Retirado)),
        (2, None),
        (3, Some(Cierre::Retirado)),
        (4, Some(Cierre::PlanSinVendedores)),
        (5, None),
    ] {
        let sale = puede(base, en(COMO_MARIA, celular), Puede::Cualquiera).await;
        assert_eq!(sale, Err(NoPuede::SinAcceso(dice)), "en el {celular}");
    }
    // Un dueño cuyo número liberaron.
    assert_eq!(liberar(base, B).await, "lista");
    let sale = puede(base, QUIEN_B, Puede::Dueno).await;
    let liberado = Some(Cierre::NumeroLiberado);
    assert_eq!(sale, Err(NoPuede::SinAcceso(liberado)));
}

/// Quien no puede no deja nada: ni la versión sube, ni el candado queda tomado.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_quien_no_puede_no_cambia_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_maria().await;
    let base = &prueba.base;
    let no_es_dueno = Err(NoPuede::NoEsDueno);
    let antes = prueba.foto_entera().await;
    assert_eq!(puede(base, COMO_MARIA, Puede::Dueno).await, no_es_dueno);
    assert_eq!(prueba.foto_entera().await, antes);
    prueba
        .sql(&format!(
            "SET lock_timeout = '30s'; UPDATE bodegas SET version = version WHERE id = '{A}'"
        ))
        .await;
    quitado(quitar(base, PIDE_A, MARIA).await);
    let antes = prueba.foto_entera().await;
    let sale = puede(base, COMO_MARIA, Puede::Cualquiera).await;
    assert_eq!(sale, Err(NoPuede::SinAcceso(None)));
    assert_eq!(prueba.foto_entera().await, antes);
    prueba
        .sql(&format!(
            "UPDATE bodegas SET version = version WHERE id = '{A}'"
        ))
        .await;
}

/// Buscar el motivo no pide otra conexión con una transacción abierta: con una sola para todo, seis que ya
/// no pueden reciben su respuesta y ninguno se queda esperando una conexión que no se va a soltar. Lo mismo
/// los cambios del dueño.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_con_una_sola_conexion_todos_responden(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion.clone());
    prueba.sembrar_con_maria().await;
    prueba
        .abrir_a_mano(en(COMO_MARIA, 1), 1, None, DIA, HORA)
        .await;
    // Con `mb_migra`, que puede lo de los dos roles.
    let una = PgPoolOptions::new()
        .max_connections(1)
        .connect_lazy_with(conexion);
    let base = Base::desde_grupos(una.clone(), una);
    quitado(quitar(&base, PIDE_A, MARIA).await);
    let mut tareas = tokio::task::JoinSet::new();
    for _ in 0..6 {
        let base = base.clone();
        tareas.spawn(async move { puede(&base, en(COMO_MARIA, 1), Puede::Cualquiera).await });
    }
    let retirada = Err(NoPuede::SinAcceso(Some(Cierre::Retirado)));
    assert_eq!(tareas.join_all().await, [retirada; 6]);
    base.salir_del_celular(QUIEN_A).await.unwrap();
    assert_eq!(prueba.anotado_en(A).await.len(), 2);
}

/// Mientras otro guarda, todos esperan el candado antes de mirar, y no solo al guardar.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_se_mira_despues_de_esperar_el_turno(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_maria().await;
    let pedidos = vec![
        (QUIEN_A, Puede::Dueno),
        (COMO_MARIA, Puede::Cualquiera),
        (COMO_MARIA, Puede::Dueno),
    ];
    // Que ninguno se adelantó lo comprueba `a_la_vez`.
    let salen = a_la_vez(&prueba, A, pedidos, |base, (quien, cual)| async move {
        puede(&base, quien, cual).await
    })
    .await;
    assert_eq!(salen, [Ok(()), Ok(()), Err(NoPuede::NoEsDueno)]);
}

// --- Los permisos ---

/// `mb_tienda` ve de una persona solo lo que hace falta, y solo de la bodega fijada. No cambia a nadie. Y
/// `mb_plataforma` no puede cambiar un rol ni un nombre: nadie cambia de rol. Lo cuidan los permisos de la
/// 0020, no el código: por eso pasa desde ya.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_lo_que_cada_rol_ve_de_una_persona(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_maria().await;
    let ver =
        "SELECT coalesce(string_agg(concat_ws('|', right(id::text, 2), rol, activo, nombre), ' '
                                          ORDER BY id), 'nadie') FROM usuarios";
    for (fijada, debe) in [
        (None, "nadie"),
        (Some(A), "a1|dueno|t a2|vendedor|t|María"),
        (Some(B), "b1|dueno|t"),
    ] {
        let mut tx = prueba.tienda.begin().await.unwrap();
        if let Some(bodega) = fijada {
            let fijar = format!("SELECT set_config('app.bodega_id', '{bodega}', true)");
            sqlx::raw_sql(AssertSqlSafe(fijar))
                .execute(&mut *tx)
                .await
                .unwrap();
        }
        let hay: String = sqlx::query_scalar(ver).fetch_one(&mut *tx).await.unwrap();
        assert_eq!(hay, debe);
    }
    for orden in [
        "SELECT celular FROM usuarios",
        "SELECT pin_hash FROM usuarios",
        "SELECT por_plan FROM usuarios",
        "UPDATE usuarios SET activo = true",
        "UPDATE usuarios SET por_plan = false",
        "DELETE FROM usuarios",
        "INSERT INTO usuarios (bodega_id, celular, rol, nombre) SELECT bodega_id, '900000009',
                'vendedor', 'Ana' FROM usuarios",
    ] {
        let sale = sqlx::raw_sql(orden).execute(&prueba.tienda).await;
        assert!(sin_permiso(sale), "mb_tienda: {orden}");
    }
    for orden in [
        "UPDATE usuarios SET rol = 'dueno'",
        "UPDATE usuarios SET nombre = 'Otra'",
        "UPDATE usuarios SET celular = '900000009'",
        "UPDATE usuarios SET bodega_id = bodega_id",
        "DELETE FROM usuarios",
    ] {
        let sale = sqlx::raw_sql(orden).execute(&prueba.plataforma).await;
        assert!(sin_permiso(sale), "mb_plataforma: {orden}");
    }
}
