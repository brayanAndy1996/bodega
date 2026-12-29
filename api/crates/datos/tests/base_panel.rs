//! Spec 020: el libro de la suscripción contra PostgreSQL, un pedido a la vez (CA-8, CA-11, CA-12 y
//! CA-14). Las carreras están en `base_panel_carreras.rs`. Al terminar cada prueba, `Saldos` comprueba
//! además que la suscripción de cada bodega es la de su libro.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::panel::{
    EJEMPLO, OTRO_ADMINISTRADOR, activacion, activada, activar, desde, deshacer, deshecha, fin,
    que_paso, que_paso_al_deshacer, ver, visto,
};
use comun::resumen::{dia_de_numero, escrito};
use comun::{A, B, CELULAR_A, Prueba, preparar};
use datos::{
    Activacion, Activada, ConPagos, NuevoAdministrador, QuienAdministra, guardar_administrador,
    hay_administrador,
};
use dominio::Dinero;
use dominio::celulares::Plan::{Basico, Negocio};
use sqlx::AssertSqlSafe;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use uuid::Uuid;

/// Las dos bodegas y los dos administradores. Devuelve el número de hoy.
async fn sembrar(prueba: &Prueba) -> i64 {
    prueba.sembrar().await;
    prueba.sembrar_administradores().await;
    prueba.hoy_en_lima().await
}

impl Prueba {
    /// Desde ahora, nada se puede anotar en la bitácora del panel.
    async fn llenar_bitacora_del_panel(&self) {
        self.sql("ALTER TABLE bitacora_admin ADD CONSTRAINT llena CHECK (false) NOT VALID")
            .await;
    }

    /// Como en `valores.md`: registrada el 2026-12-22, su prueba cubre hasta el 2027-01-06, 15 días
    /// después. Activa 1 mes, y se sabe hasta cuándo.
    async fn con_un_pago(&self, id: u128) -> (ConPagos, i64) {
        let fin = fin(&ver(&self.base, A).await);
        let queda = self.mas_meses(fin, 1).await;
        let pedido = activacion(id, Basico, 1, 3000, queda);
        (activada(&self.base, A, pedido).await, queda)
    }
}

// --- Activar ---

/// F1 con las fechas de hoy: el plan nuevo vale enseguida, la prueba no se pierde, y la otra bodega
/// sigue igual. La base guarda las 00:00 de Lima.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_activar_cambia_el_plan_y_la_fecha(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let hoy = sembrar(&prueba).await;
    let recien = ver(&prueba.base, A).await;
    let prueba_fin = escrito(hoy + 16);
    assert_eq!(visto(&recien), format!("negocio|{prueba_fin}|-"));
    assert_eq!(recien.hoy, dia_de_numero(hoy));
    assert_eq!(recien.bodega.id, A);
    assert_eq!(recien.bodega.nombre, "Bodega inventada A");
    assert_eq!(recien.bodega.celular.as_deref(), Some(CELULAR_A));
    assert_eq!(recien.bodega.registrada, dia_de_numero(hoy));
    let de_b = visto(&ver(&prueba.base, B).await);

    let queda = prueba.mas_meses(hoy + 16, 1).await;
    let vista = activada(&prueba.base, A, activacion(0xC1, Basico, 1, 3000, queda)).await;
    let (dia, queda) = (escrito(hoy), escrito(queda));
    assert_eq!(
        visto(&vista),
        format!(
            "basico|{prueba_fin}|{queda}\n\
             deshacer 00c1: negocio|{prueba_fin}|-\n\
             00c1|{dia}|ejemplo|basico|1|3000|{queda}"
        )
    );
    assert!(vista == ver(&prueba.base, A).await, "no es lo que se ve");
    let guardado =
        "SELECT concat_ws('|', plan, pago_hasta AT TIME ZONE 'America/Lima') FROM bodegas
                     ORDER BY id";
    assert_eq!(
        prueba.textos(guardado).await,
        [format!("basico|{queda} 00:00:00"), "negocio".to_owned()]
    );
    assert_eq!(visto(&ver(&prueba.base, B).await), de_b);
    assert_eq!(
        prueba.bitacora_del_panel().await,
        ["ejemplo|bodega_activada|a|c1|3000"]
    );
    // En la bitácora de la bodega, que lee su dueño, no queda nada.
    assert_eq!(prueba.bitacora().await, Vec::<String>::new());
}

/// Desde qué día se cuenta en cada estado, con el día de la base: en la gracia, desde el vencimiento;
/// al sexto día, desde hoy.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_11_se_cuenta_desde_el_vencimiento_o_desde_hoy(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    let hoy = sembrar(&prueba).await;
    // Todo en días de aquí a hoy; `fin` es el primer día que ya no cubre.
    for (n, (prueba_fin, pago_fin, desde, meses)) in (0..).zip([
        (1, None, 1, 1),
        (0, None, 0, 1),
        (-4, None, -4, 1),
        (-5, None, 0, 1),
        (-30, None, 0, 12),
        (-40, Some(20), 20, 1),
        (-40, Some(20), 20, 12),
        (-40, Some(0), 0, 2),
        (-40, Some(-4), -4, 1),
        (-40, Some(-5), 0, 1),
        // La prueba llega más lejos que lo pagado.
        (10, Some(5), 10, 1),
    ]) {
        let quien = prueba.otra_bodega(n).await;
        prueba.prueba_hasta(quien.bodega, hoy + prueba_fin).await;
        if let Some(pago_fin) = pago_fin {
            let bodega = quien.bodega;
            prueba
                .sembrar_pago_hasta(bodega, 0xC0, "negocio", hoy + pago_fin)
                .await;
        }
        let que = format!("{prueba_fin}, {pago_fin:?}, {meses}");
        let queda = prueba.mas_meses(hoy + desde, meses).await;
        // Un día más o un día menos no es lo que se vio.
        for otra in [queda - 1, queda + 1] {
            let pedido = activacion(0xC1, Negocio, meses, 0, otra);
            let respuesta = activar(&prueba.base, quien.bodega, pedido).await;
            assert_eq!(que_paso(&respuesta), "cambiada", "{que}");
        }
        let pedido = activacion(0xC1, Negocio, meses, 0, queda);
        let vista = activada(&prueba.base, quien.bodega, pedido).await;
        assert_eq!(fin(&vista), queda, "{que}");
        assert_eq!(vista.bodega.plazo.pago, Some(dia_de_numero(queda)), "{que}");
    }
}

/// Lo que no se puede: pasar de 24 meses, una fecha que ya no es, o una bodega que no existe. Nada
/// cambia, y el identificador queda libre.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_lo_que_no_se_activa_no_cambia_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let hoy = sembrar(&prueba).await;
    // Pagado hasta un año justo: 12 meses más es el tope; pagado un día más, ya no.
    let en_un_anio = prueba.mas_meses(hoy, 24).await;
    let un_anio_antes = (hoy + 360..=hoy + 370).rev();
    let mut limite = 0;
    for dia in un_anio_antes {
        if prueba.mas_meses(dia, 12).await <= en_un_anio {
            limite = dia;
            break;
        }
    }
    prueba
        .sembrar_pago_hasta(A, 0xC0, "negocio", limite + 1)
        .await;
    prueba.sembrar_pago_hasta(B, 0xC0, "negocio", limite).await;
    let antes = prueba.foto_del_panel().await;
    let pasada = prueba.mas_meses(limite + 1, 12).await;
    let nadie = Uuid::from_u128(0xF);
    let cerca = prueba.mas_meses(limite + 1, 1).await;
    for (bodega, pedido, debe) in [
        (
            A,
            activacion(0xC1, Basico, 12, 3000, pasada),
            "pasa del tope",
        ),
        // El tope se dice aunque la fecha tampoco sea.
        (A, activacion(0xC1, Basico, 12, 3000, hoy), "pasa del tope"),
        (A, activacion(0xC1, Basico, 1, 3000, cerca - 1), "cambiada"),
        (A, activacion(0xC1, Basico, 2, 3000, cerca), "cambiada"),
        (nadie, activacion(0xC1, Basico, 1, 3000, cerca), "no existe"),
    ] {
        let respuesta = activar(&prueba.base, bodega, pedido).await;
        assert_eq!(que_paso(&respuesta), debe, "{pedido:?}");
        assert_eq!(prueba.foto_del_panel().await, antes, "{pedido:?}");
    }
    assert!(prueba.base.bodega_del_panel(nadie).await.unwrap().is_none());

    activada(&prueba.base, A, activacion(0xC1, Basico, 1, 3000, cerca)).await;
    let justo = prueba.mas_meses(limite, 12).await;
    activada(&prueba.base, B, activacion(0xC1, Basico, 12, 3000, justo)).await;
}

/// Los meses, el plan y los montos de los extremos se guardan y vuelven iguales.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_el_pago_se_guarda_como_se_mando(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let mut va = sembrar(&prueba).await + 16;
    let mut esperados = Vec::new();
    let pagos = [
        (Negocio, 1, 0),
        (Basico, 12, 9_999_999),
        (Negocio, 3, 1),
        (Basico, 2, 3050),
    ];
    for (n, (plan, meses, monto)) in (0xC1..).zip(pagos) {
        va = prueba.mas_meses(va, meses).await;
        let quien = if n % 2 == 0 {
            OTRO_ADMINISTRADOR
        } else {
            EJEMPLO
        };
        let pedido = activacion(n, plan, meses, monto, va);
        let respuesta = prueba.base.activar(desde(quien), A, pedido).await.unwrap();
        let Activada::Lista(vista) = respuesta else {
            panic!("{pedido:?}: {}", que_paso(&respuesta));
        };
        assert_eq!(vista.bodega.plan, plan);
        esperados.insert(0, (pedido, n % 2 == 0));
        let vistos: Vec<_> = vista
            .pagos
            .iter()
            .map(|p| {
                let pedido = Activacion {
                    id: p.id,
                    plan: p.plan,
                    meses: p.meses,
                    monto: p.monto,
                    ultimo_dia: dia_de_numero(comun::resumen::dia_numero(p.hasta) - 1),
                };
                (pedido, p.administrador == "otro")
            })
            .collect();
        assert_eq!(vistos, esperados);
    }
    assert_eq!(
        prueba.bitacora_del_panel().await,
        [
            "ejemplo|bodega_activada|a|c1|0",
            "otro|bodega_activada|a|c2|9999999",
            "ejemplo|bodega_activada|a|c3|1",
            "otro|bodega_activada|a|c4|3050",
        ]
    );
    prueba.bitacora_y_libro_cuadran().await;
}

// --- Repetir ---

/// El mismo pedido otra vez, antes y después de deshacerlo: responde con la bodega de ahora y no
/// cambia nada. No revive.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_repetir_no_activa_otra_vez_ni_revive(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let hoy = sembrar(&prueba).await;
    let queda = prueba.mas_meses(hoy + 16, 1).await;
    let pedido = activacion(0xC1, Basico, 1, 3000, queda);
    let vista = activada(&prueba.base, A, pedido).await;
    let repetir = async || {
        let antes = prueba.foto_del_panel().await;
        let vista = activada(&prueba.base, A, pedido).await;
        assert_eq!(prueba.foto_del_panel().await, antes);
        vista
    };
    assert!(repetir().await == vista, "ya no se ve igual");

    // Con otra encima: responde como está ahora, y al otro administrador también.
    let mas = prueba.mas_meses(queda, 2).await;
    let encima = activada(&prueba.base, A, activacion(0xC2, Negocio, 2, 9000, mas)).await;
    assert!(repetir().await == encima, "no es la de ahora");
    let antes = prueba.foto_del_panel().await;
    let otro = prueba.base.activar(desde(OTRO_ADMINISTRADOR), A, pedido);
    assert_eq!(que_paso(&otro.await.unwrap()), "lista");
    assert_eq!(prueba.foto_del_panel().await, antes);

    deshecha(&prueba.base, A, 0xC2).await;
    let sin_ninguna = deshecha(&prueba.base, A, 0xC1).await;
    assert!(repetir().await == sin_ninguna, "revivió");
    assert_eq!(fin(&sin_ninguna), hoy + 16);
    assert_eq!(
        prueba.bitacora_del_panel().await,
        [
            "ejemplo|bodega_activada|a|c1|3000",
            "ejemplo|bodega_activada|a|c2|9000",
            "ejemplo|activacion_deshecha|a|c2",
            "ejemplo|activacion_deshecha|a|c1",
        ]
    );
}

/// Repetir un pago que llegó cerca del tope responde que ya está, no que se pasa: ese pago no se
/// vuelve a sumar.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_repetir_uno_que_llego_al_tope_no_se_pasa(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    let hoy = sembrar(&prueba).await;
    let queda = prueba.mas_meses(hoy + 16, 12).await;
    let pedido = activacion(0xC1, Negocio, 12, 90_000, queda);
    let vista = activada(&prueba.base, A, pedido).await;
    let otra_vez = prueba.mas_meses(queda, 12).await;
    let nuevo = activacion(0xC2, Negocio, 12, 90_000, otra_vez);
    let respuesta = activar(&prueba.base, A, nuevo).await;
    assert_eq!(que_paso(&respuesta), "pasa del tope");
    assert!(activada(&prueba.base, A, pedido).await == vista);
}

/// El mismo identificador con otro plan, meses, monto o día: vale el primero, también si ya se deshizo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_el_mismo_identificador_con_otros_datos(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    let hoy = sembrar(&prueba).await;
    let (_, queda) = prueba.con_un_pago(0xC1).await;
    let dos = prueba.mas_meses(hoy + 16, 2).await;
    let mas = prueba.mas_meses(queda, 1).await;
    for deshecho in [false, true] {
        if deshecho {
            deshecha(&prueba.base, A, 0xC1).await;
        }
        let antes = prueba.foto_del_panel().await;
        for pedido in [
            activacion(0xC1, Negocio, 1, 3000, queda),
            activacion(0xC1, Basico, 2, 3000, queda),
            activacion(0xC1, Basico, 2, 3000, dos),
            activacion(0xC1, Basico, 1, 3001, queda),
            activacion(0xC1, Basico, 1, 0, queda),
            activacion(0xC1, Basico, 1, 3000, queda + 1),
            activacion(0xC1, Basico, 1, 3000, queda - 1),
            // Lo que valdría si fuera un pago nuevo.
            activacion(0xC1, Basico, 1, 3000, mas),
        ] {
            let respuesta = activar(&prueba.base, A, pedido).await;
            assert_eq!(que_paso(&respuesta), "ya guardada", "{pedido:?}");
            assert_eq!(prueba.foto_del_panel().await, antes, "{pedido:?}");
        }
    }
}

// --- Deshacer ---

/// F4 y F1: al deshacer las dos queda como recién registrada. Deshacer otra vez no cambia nada, y una
/// que no es la última, tampoco.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_deshacer_devuelve_el_plan_y_la_fecha_de_antes(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    let hoy = sembrar(&prueba).await;
    let recien = visto(&ver(&prueba.base, A).await);
    let (con_f1, queda) = prueba.con_un_pago(0xC1).await;
    let mas = prueba.mas_meses(queda, 1).await;
    let con_f4 = activada(&prueba.base, A, activacion(0xC4, Negocio, 1, 5000, mas)).await;
    let [dia, prueba_fin, f1, f4] = [hoy, hoy + 16, queda, mas].map(escrito);
    assert_eq!(
        visto(&con_f4),
        format!(
            "negocio|{prueba_fin}|{f4}\n\
             deshacer 00c4: basico|{prueba_fin}|{f1}\n\
             00c4|{dia}|ejemplo|negocio|1|5000|{f4}\n\
             00c1|{dia}|ejemplo|basico|1|3000|{f1}"
        )
    );

    let sin_cambios = async |id: u128, debe: &str| {
        let antes = prueba.foto_del_panel().await;
        let respuesta = deshacer(&prueba.base, A, id).await;
        assert_eq!(que_paso_al_deshacer(&respuesta), debe, "{id:x}");
        assert_eq!(prueba.foto_del_panel().await, antes, "{id:x}");
    };
    sin_cambios(0xC1, "cambiada").await;

    let sin_f4 = deshecha(&prueba.base, A, 0xC4).await;
    assert_eq!(
        visto(&sin_f4),
        format!(
            "basico|{prueba_fin}|{f1}\n\
             deshacer 00c1: negocio|{prueba_fin}|-\n\
             00c4|{dia}|ejemplo|negocio|1|5000|{f4}|deshecho\n\
             00c1|{dia}|ejemplo|basico|1|3000|{f1}"
        )
    );
    assert!(sin_f4.bodega == con_f1.bodega, "no es la de antes");
    sin_cambios(0xC4, "lista").await;

    let sin_nada = deshecha(&prueba.base, A, 0xC1).await;
    assert_eq!(
        visto(&sin_nada),
        format!(
            "{recien}\n\
             00c4|{dia}|ejemplo|negocio|1|5000|{f4}|deshecho\n\
             00c1|{dia}|ejemplo|basico|1|3000|{f1}|deshecho"
        )
    );
    for id in [0xC1, 0xC4] {
        sin_cambios(id, "lista").await;
    }
    prueba.bitacora_y_libro_cuadran().await;
}

/// Cuál es la última lo dice el orden del libro, no la hora ni el identificador: tres con la misma hora,
/// y tres con la hora al revés porque el reloj del servidor se atrasó. Se ven y se deshacen en su orden.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_la_ultima_no_se_elige_por_la_hora(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    sembrar(&prueba).await;
    let base = &prueba.base;
    for (caso, hora, ids) in [
        ("a la misma hora", "now()", [0xD3, 0xD2, 0xD1]),
        (
            "con la hora al revés",
            "now() - numero * interval '1 minute'",
            [0xE3, 0xE2, 0xE1],
        ),
    ] {
        for id in ids {
            let queda = prueba.mas_meses(fin(&ver(base, A).await), 1).await;
            activada(base, A, activacion(id, Negocio, 1, 3000, queda)).await;
        }
        prueba
            .sql(&format!("UPDATE pagos_suscripcion SET en = {hora}"))
            .await;
        let en_orden = ids.map(Uuid::from_u128);
        for quedan in (1..=3).rev() {
            let vista = ver(base, A).await;
            let ultima = vista.al_deshacer.map(|si| si.activacion);
            assert_eq!(
                ultima,
                Some(en_orden[quedan - 1]),
                "{caso}, quedan {quedan}"
            );
            // De la más nueva a la más vieja, también las deshechas.
            let vistas: Vec<Uuid> = vista.pagos.iter().map(|p| p.id).take(3).collect();
            let al_reves: Vec<Uuid> = en_orden.into_iter().rev().collect();
            assert_eq!(vistas, al_reves, "{caso}, quedan {quedan}");
            for id in &ids[..quedan - 1] {
                let respuesta = deshacer(base, A, *id).await;
                assert_eq!(
                    que_paso_al_deshacer(&respuesta),
                    "cambiada",
                    "{caso}, {id:x}"
                );
            }
            deshecha(base, A, ids[quedan - 1]).await;
        }
        assert_eq!(ver(base, A).await.al_deshacer, None, "{caso}");
    }
}

/// Corregir es deshacer y activar otra vez. Lo que se deshace después es siempre la última que vale,
/// aunque en medio haya deshechas, y una ya deshecha se puede volver a pedir sin que cambie nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_corregir_es_deshacer_y_activar_otra_vez(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    sembrar(&prueba).await;
    let base = &prueba.base;
    let (_, uno) = prueba.con_un_pago(0xC1).await;
    let dos = prueba.mas_meses(uno, 12).await;
    activada(base, A, activacion(0xC2, Negocio, 12, 1, dos)).await;
    deshecha(base, A, 0xC2).await;
    let bien = prueba.mas_meses(uno, 2).await;
    activada(base, A, activacion(0xC3, Negocio, 2, 9000, bien)).await;
    let luego = prueba.mas_meses(bien, 1).await;
    activada(base, A, activacion(0xC5, Basico, 1, 3000, luego)).await;

    // La 2 se deshizo cuando era la última: pedirlo otra vez no toca las que vinieron después.
    let antes = prueba.foto_del_panel().await;
    let vista = deshecha(base, A, 0xC2).await;
    assert_eq!((vista.bodega.plan, fin(&vista)), (Basico, luego));
    assert_eq!(prueba.foto_del_panel().await, antes);
    for id in [0xC1, 0xC3] {
        let respuesta = deshacer(base, A, id).await;
        assert_eq!(que_paso_al_deshacer(&respuesta), "cambiada", "{id:x}");
    }

    let mut vistas = Vec::new();
    for id in [0xC5, 0xC3, 0xC1] {
        let ofrecida = ver(base, A).await.al_deshacer.unwrap();
        assert_eq!(ofrecida.activacion, Uuid::from_u128(id));
        let vista = deshecha(base, A, id).await;
        assert_eq!(vista.bodega.plan, ofrecida.plan, "{id:x}");
        assert_eq!(vista.bodega.plazo, ofrecida.plazo, "{id:x}");
        vistas.push((vista.bodega.plan, vista.bodega.plazo.pago));
    }
    let [bien, uno] = [bien, uno].map(|dia| Some(dia_de_numero(dia)));
    assert_eq!(vistas, [(Negocio, bien), (Basico, uno), (Negocio, None)]);
    let vista = ver(base, A).await;
    assert!(vista.al_deshacer.is_none());
    assert!(vista.pagos.iter().all(|pago| pago.deshecho));
    prueba.bitacora_y_libro_cuadran().await;
}

/// La de otra bodega, una que no existe, y una bodega que no existe.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_solo_se_deshace_una_de_esa_bodega(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    sembrar(&prueba).await;
    prueba.con_un_pago(0xC1).await;
    let antes = prueba.foto_del_panel().await;
    for (bodega, id, debe) in [
        (B, 0xC1, "no es suya"),
        (A, 0xC2, "no es suya"),
        (Uuid::from_u128(0xF), 0xC1, "no existe"),
    ] {
        let respuesta = deshacer(&prueba.base, bodega, id).await;
        assert_eq!(que_paso_al_deshacer(&respuesta), debe, "{bodega} {id:x}");
        assert_eq!(prueba.foto_del_panel().await, antes);
    }
}

/// Se ven los 24 más nuevos, deshechos o no, sin una fila por cada vez que se deshizo. Lo que se puede
/// deshacer está aunque quede más atrás.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_se_ven_los_24_pagos_mas_nuevos(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    sembrar(&prueba).await;
    let (_, uno) = prueba.con_un_pago(0x01).await;
    let mas = prueba.mas_meses(uno, 1).await;
    for id in 2..=30 {
        activada(&prueba.base, A, activacion(id, Negocio, 1, 100, mas)).await;
        deshecha(&prueba.base, A, id).await;
    }
    let vista = ver(&prueba.base, A).await;
    let ids: Vec<_> = vista.pagos.iter().map(|p| p.id.as_u128()).collect();
    assert_eq!(ids, (7..=30).rev().collect::<Vec<_>>());
    let de_vuelta = vista.al_deshacer.map(|si| si.activacion.as_u128());
    assert_eq!(de_vuelta, Some(1));
    // Uno vivo encima se ve sin deshacer, y es el que se ofrece.
    let vista = activada(&prueba.base, A, activacion(31, Negocio, 1, 100, mas)).await;
    let deshechos: Vec<_> = vista.pagos.iter().map(|p| p.deshecho).collect();
    assert_eq!((deshechos.len(), deshechos[0]), (24, false));
    assert!(deshechos[1..].iter().all(|deshecho| *deshecho));
    assert_eq!(vista.al_deshacer.unwrap().activacion.as_u128(), 31);
    prueba.bitacora_y_libro_cuadran().await;
}

// --- CA-14: la acción y su fila, o ninguna ---

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_14_sin_su_fila_no_se_activa_ni_se_deshace(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    sembrar(&prueba).await;
    let (_, queda) = prueba.con_un_pago(0xC1).await;
    prueba.llenar_bitacora_del_panel().await;
    let antes = prueba.foto_del_panel().await;
    let mas = prueba.mas_meses(queda, 1).await;
    let pedido = activacion(0xC2, Negocio, 1, 3000, mas);
    let activa = prueba.base.activar(desde(EJEMPLO), A, pedido).await;
    assert!(activa.is_err(), "activar no avisó");
    assert_eq!(prueba.foto_del_panel().await, antes);
    let deshace = prueba
        .base
        .deshacer(desde(EJEMPLO), A, Uuid::from_u128(0xC1));
    assert!(deshace.await.is_err(), "deshacer no avisó");
    assert_eq!(prueba.foto_del_panel().await, antes);
}

const PRIMERO: NuevoAdministrador<'static> = NuevoAdministrador {
    usuario: "ejemplo",
    clave_hash: "inventado-uno",
    sal: [1; 16],
    paso: 100,
};

/// Crear, renovar, entrar, salir y el bloqueo de los códigos dejan una fila cada uno. Lo que no pasó o
/// se repite, ninguna.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_14_cada_accion_de_la_cuenta_deja_una_fila(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar().await;
    let (base, url) = (&prueba.base, prueba.url_de_migra());
    assert!(!hay_administrador(&url, "ejemplo").await.unwrap());
    assert!(base.administrador("ejemplo").await.unwrap().is_none());
    assert_eq!(prueba.bitacora_del_panel().await, Vec::<String>::new());

    assert!(guardar_administrador(&url, PRIMERO).await.unwrap(), "nuevo");
    assert!(hay_administrador(&url, "ejemplo").await.unwrap());
    let cuenta = base.administrador("ejemplo").await.unwrap().unwrap();
    let entro = base.entrar_al_panel(&cuenta, 101, &[1; 32]).await.unwrap();
    assert!(entro.is_some());
    // El mismo código, y uno de antes: no entran.
    for (n, paso) in [(2, 101), (3, 100), (4, 0)] {
        let entro = base.entrar_al_panel(&cuenta, paso, &[n; 32]).await;
        assert!(entro.unwrap().is_none(), "{paso}");
    }
    let esperado = QuienAdministra {
        administrador: cuenta.id,
    };
    assert_eq!(
        base.sesion_del_panel(&[1; 32]).await.unwrap(),
        Some(esperado)
    );
    base.anotar_codigo_bloqueado(cuenta.id).await.unwrap();
    for _ in 0..3 {
        base.salir_del_panel(&[1; 32]).await.unwrap();
    }
    base.salir_del_panel(&[0xEE; 32]).await.unwrap();
    assert!(base.sesion_del_panel(&[1; 32]).await.unwrap().is_none());
    // Ahora con la cuenta renovada: la de antes ya no entra, y no deja fila.
    let renovado = NuevoAdministrador {
        clave_hash: "inventado-dos",
        sal: [2; 16],
        paso: 200,
        ..PRIMERO
    };
    let creado = guardar_administrador(&url, renovado).await.unwrap();
    assert!(!creado, "ya existía");
    let entro = base.entrar_al_panel(&cuenta, 201, &[5; 32]).await.unwrap();
    assert!(entro.is_none(), "entró con la cuenta de antes");

    let esperadas = [
        "ejemplo|administrador_creado|-|-",
        "ejemplo|ingreso|-|-",
        "ejemplo|codigo_bloqueado|-|-",
        "ejemplo|salida|-|-",
        "ejemplo|administrador_renovado|-|-",
    ];
    assert_eq!(prueba.bitacora_del_panel().await, esperadas);
}

/// Sin poder anotar, no se crea, no se renueva, no se entra y no se sale.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_14_sin_su_fila_no_cambia_la_cuenta_ni_la_sesion(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    let (base, url) = (&prueba.base, prueba.url_de_migra());
    guardar_administrador(&url, PRIMERO).await.unwrap();
    let cuenta = base.administrador("ejemplo").await.unwrap().unwrap();
    let entro = base.entrar_al_panel(&cuenta, 101, &[1; 32]).await.unwrap();
    assert!(entro.is_some());
    prueba.llenar_bitacora_del_panel().await;
    let antes = prueba.foto_del_panel().await;
    for usuario in ["ejemplo", "otro"] {
        let nuevo = NuevoAdministrador { usuario, ..PRIMERO };
        let guardado = guardar_administrador(&url, nuevo).await;
        assert!(guardado.is_err(), "{usuario}");
        assert_eq!(prueba.foto_del_panel().await, antes, "{usuario}");
    }
    let entra = base.entrar_al_panel(&cuenta, 102, &[2; 32]).await;
    assert!(entra.is_err(), "el ingreso no avisó");
    assert_eq!(prueba.foto_del_panel().await, antes);
    let sale = base.salir_del_panel(&[1; 32]).await;
    assert!(sale.is_err(), "la salida no avisó");
    assert_eq!(prueba.foto_del_panel().await, antes);
}

/// RNF-11: ni el dueño de las tablas la cambia, y solo borra lo de más de 2 años.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_14_la_bitacora_no_se_cambia_y_se_borra_solo_lo_viejo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    sembrar(&prueba).await;
    for (n, hace) in [
        (1, "1 hour"),
        (2, "2 years -1 days"),
        (3, "2 years 1 day"),
        (4, "5 years"),
    ] {
        prueba
            .sql(&format!(
                "INSERT INTO bitacora_admin (administrador_id, accion, bodega_id, despues, en)
                 VALUES ('{}', 'bodega_activada', '{A}', {n}, now() - interval '{hace}')",
                EJEMPLO.administrador
            ))
            .await;
    }
    let antes = prueba.foto_del_panel().await;
    for orden in [
        "UPDATE bitacora_admin SET despues = 9",
        "UPDATE bitacora_admin SET despues = 9 WHERE despues = 4",
        "UPDATE bitacora_admin SET en = now() - interval '3 years' WHERE despues = 1",
        "DELETE FROM bitacora_admin WHERE despues = 1",
        "DELETE FROM bitacora_admin WHERE despues = 2",
        // Con una sola fila reciente, no se borra ninguna.
        "DELETE FROM bitacora_admin",
        "TRUNCATE bitacora_admin",
        "TRUNCATE administradores CASCADE",
    ] {
        let resultado = prueba.intentar_sql(orden).await;
        let error = resultado.err().unwrap_or_else(|| panic!("pasó: {orden}"));
        let mensaje = error.to_string();
        assert!(
            mensaje.contains("la bitácora no se cambia ni se borra"),
            "{orden}: {mensaje}"
        );
        assert_eq!(prueba.foto_del_panel().await, antes, "{orden}");
    }
    // Tampoco se borra a un administrador para borrar lo que hizo.
    let persona = "DELETE FROM administradores WHERE usuario = 'ejemplo'";
    assert!(prueba.intentar_sql(persona).await.is_err());

    let quedan = "SELECT string_agg(despues::text, ',' ORDER BY despues) FROM bitacora_admin";
    prueba
        .sql("DELETE FROM bitacora_admin WHERE en < now() - interval '2 years'")
        .await;
    assert_eq!(prueba.texto(quedan).await, "1,2");
    // Una bodega se va con su libro, y lo que se hizo desde el panel queda.
    prueba.sembrar_pago_hasta(A, 0xC1, "basico", 30_000).await;
    prueba
        .sql(&format!("DELETE FROM bodegas WHERE id = '{A}'"))
        .await;
    assert_eq!(prueba.texto(quedan).await, "1,2");
    let libro = "SELECT count(*)::text FROM pagos_suscripcion";
    assert_eq!(prueba.texto(libro).await, "0");
}

// --- CA-8: el libro, con el rol del panel ---

/// Con SQL directo, `mb_plataforma` solo mueve la suscripción agregando una fila, y lo de antes lo pone
/// la base. Una fila que choca no mueve nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_el_libro_mueve_la_suscripcion_y_copia_lo_de_antes(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    sembrar(&prueba).await;
    let agregar = |bodega: Uuid, id: u128, plan: &str, hasta: &str| {
        let (id, quien) = (Uuid::from_u128(id), EJEMPLO.administrador);
        AssertSqlSafe(format!(
            "INSERT INTO pagos_suscripcion (bodega_id, id, administrador_id, meses, monto, plan, hasta)
             VALUES ('{bodega}', '{id}', '{quien}', 1, 3000, '{plan}', '{hasta}')"
        ))
    };
    let en_plataforma = async |orden| {
        sqlx::raw_sql(orden)
            .execute(&prueba.plataforma)
            .await
            .map(|_| ())
    };
    let (una, dos) = ("2027-02-07 05:00:00+00", "2027-03-07 05:00:00+00");
    en_plataforma(agregar(A, 1, "basico", una)).await.unwrap();
    en_plataforma(agregar(A, 2, "negocio", dos)).await.unwrap();
    let libro =
        "SELECT concat_ws('|', right(id::text, 1), plan, to_char(hasta, 'MM-DD'), plan_antes,
                                  coalesce(to_char(hasta_antes, 'MM-DD'), '-'))
                   FROM pagos_suscripcion ORDER BY numero";
    let filas = ["1|basico|02-07|negocio|-", "2|negocio|03-07|basico|02-07"];
    assert_eq!(prueba.textos(libro).await, filas);
    let antes = prueba.foto_del_panel().await;

    // El mismo identificador otra vez, una bodega que no existe, y filas que no cumplen las reglas.
    let nadie = Uuid::from_u128(0xF);
    let deshace = |id: u128, resto: &str| {
        let quien = EJEMPLO.administrador;
        AssertSqlSafe(format!(
            "INSERT INTO pagos_suscripcion (bodega_id, administrador_id, deshace, plan, meses, monto)
             VALUES ('{A}', '{quien}', '{}', 'negocio', {resto})",
            Uuid::from_u128(id)
        ))
    };
    for orden in [
        agregar(A, 1, "basico", dos),
        agregar(nadie, 3, "basico", dos),
        agregar(A, 3, "oro", dos),
        deshace(9, "NULL, NULL"),
        deshace(2, "1, NULL"),
        deshace(2, "NULL, 0"),
    ] {
        assert!(en_plataforma(orden).await.is_err());
        assert_eq!(prueba.foto_del_panel().await, antes);
    }
    // Dos filas de la misma bodega en una sola orden copiaron las dos lo mismo: la segunda no parte de
    // donde quedó la primera. No entra ninguna, tampoco la de otra bodega que iba con ellas.
    let juntas = |filas: &[(Uuid, &str, &str)]| {
        let filas: Vec<String> = filas
            .iter()
            .map(|(bodega, plan, hasta)| {
                let quien = EJEMPLO.administrador;
                format!("('{bodega}', '{quien}', 1, 3000, '{plan}', '{hasta}')")
            })
            .collect();
        AssertSqlSafe(format!(
            "INSERT INTO pagos_suscripcion (bodega_id, administrador_id, meses, monto, plan, hasta)
             VALUES {}",
            filas.join(", ")
        ))
    };
    let tres = "2027-04-07 05:00:00+00";
    for filas in [
        &[(A, "negocio", una), (A, "negocio", tres)][..],
        &[(A, "negocio", tres), (A, "basico", tres)],
        &[(A, "negocio", tres), (A, "negocio", tres)],
        &[
            (A, "negocio", tres),
            (B, "basico", tres),
            (A, "basico", una),
        ],
    ] {
        let error = en_plataforma(juntas(filas)).await.unwrap_err();
        let error = error.to_string();
        assert!(
            error.contains("el pago no parte de cómo está la bodega"),
            "{error}"
        );
        assert_eq!(prueba.foto_del_panel().await, antes, "{filas:?}");
    }
    // Y los topes de los meses y del monto.
    for (meses, monto) in [(0, 0), (13, 0), (1, -1), (1, 10_000_000)] {
        let orden = format!(
            "INSERT INTO pagos_suscripcion (bodega_id, administrador_id, meses, monto, plan, hasta)
             VALUES ('{A}', '{}', {meses}, {monto}, 'negocio', '{dos}')",
            EJEMPLO.administrador
        );
        let resultado = en_plataforma(AssertSqlSafe(orden)).await;
        assert!(resultado.is_err(), "{meses}, {monto}");
        assert_eq!(prueba.foto_del_panel().await, antes);
    }
}

/// Lo mismo desde el código: sin las filas de otra bodega, y con el monto que se pidió.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_08_cada_bodega_tiene_su_propio_libro(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let hoy = sembrar(&prueba).await;
    let queda = prueba.mas_meses(hoy + 16, 1).await;
    for (bodega, plan, monto) in [(A, Basico, 3000), (B, Negocio, 5000)] {
        let id = if bodega == A { 0xC1 } else { 0xC2 };
        activada(&prueba.base, bodega, activacion(id, plan, 1, monto, queda)).await;
    }
    for (bodega, id, monto) in [(A, 0xC1, 3000), (B, 0xC2, 5000)] {
        let vista = ver(&prueba.base, bodega).await;
        let pagos: Vec<_> = vista
            .pagos
            .iter()
            .map(|p| (p.id.as_u128(), p.monto))
            .collect();
        assert_eq!(pagos, [(id, Dinero::centimos(monto))]);
        let id = Some(Uuid::from_u128(id));
        assert_eq!(vista.al_deshacer.map(|si| si.activacion), id);
    }
}
