//! Spec 020, CA-13: al pasar de Negocio a Básico, activando o deshaciendo, queda abierto solo el último
//! celular que usó el dueño, y lo ya vendido en los demás entra sin marca. Renovar Básico no cierra nada.
//!
//! Desde la 023 salen además todos los vendedores, también del celular que queda, y no vuelven a entrar
//! hasta que el dueño les dé un código (RF-102). Lo que eso cambia en ellos está en `base_vendedores_plan.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::celulares::{DIA, HORA, MINUTO, entrar};
use comun::panel::{activacion, activada, desde, deshecha, fin, ver};
use comun::ventas::{Cuando, DeVenta, YAPE, otro, vender, venta};
use comun::{A, B, PIN_HASH, Prueba, QUIEN_A, en_ese_orden, preparar};
use datos::{Activada, Apertura, Cierre, Entrada, Quien, Vendido, motivo};
use dominio::celulares::Plan::{Basico, Negocio};
use dominio::horas::{Relojes, situar};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use uuid::Uuid;

const DE_A: &str = "bodega_id = '00000000-0000-0000-0000-00000000000a'";

const VENDEDOR: Quien = Quien {
    usuario: Uuid::from_u128(0xA2),
    ..QUIEN_A
};

/// Esa persona en el celular `n`.
fn en(quien: Quien, n: u8) -> Quien {
    Quien {
        dispositivo: Uuid::from_u128(0xD0 + u128::from(n)),
        ..quien
    }
}

/// La bodega con un vendedor y sin ninguna sesión en A. Devuelve cuándo acaba la prueba.
async fn sembrar(prueba: &Prueba) -> i64 {
    prueba.abrir().await;
    prueba.sembrar_administradores().await;
    prueba
        .sembrar_persona(A, VENDEDOR.usuario, "900000002", "vendedor")
        .await;
    prueba.sin_sesiones().await;
    let hoy = prueba.hoy_en_lima().await;
    prueba.prueba_hasta(A, hoy + 16).await;
    hoy + 16
}

impl Prueba {
    async fn sin_sesiones(&self) {
        self.sql(&format!("DELETE FROM sesiones WHERE {DE_A}"))
            .await;
    }

    /// Tres celulares, y el último que usó el dueño es el 2. En el 1 el vendedor vendió hace un minuto,
    /// pero el dueño lo dejó hace 3 horas, aunque entró en él después que en el 2; el 3 es solo del
    /// vendedor. En el 2 también entró el vendedor.
    async fn con_tres_celulares(&self) {
        for (quien, n, celular, entro, usado) in [
            (QUIEN_A, 1, 1, 4 * HORA, 3 * HORA),
            (VENDEDOR, 2, 1, 2 * DIA, MINUTO),
            (QUIEN_A, 3, 2, 2 * DIA, 2 * HORA),
            (VENDEDOR, 4, 2, 2 * DIA, 5 * HORA),
            (VENDEDOR, 5, 3, 2 * DIA, HORA),
        ] {
            self.abrir_a_mano(en(quien, celular), n, None, entro, usado)
                .await;
        }
        // Una que ya se había cerrado, del celular que el dueño usó más tarde de todos.
        self.abrir_a_mano(en(QUIEN_A, 4), 6, None, 2 * DIA, 0).await;
        self.cerrar_en(6, "salir", self.ahora().await).await;
    }

    /// Cuántos celulares tiene abiertos A.
    async fn abiertos(&self) -> String {
        self.texto(&format!(
            "SELECT count(DISTINCT dispositivo)::text FROM sesiones
              WHERE {DE_A} AND cerrada_en IS NULL"
        ))
        .await
    }

    /// Activa un mes desde lo que se ve ahora.
    async fn activar_un_mes(&self, id: u128, plan: dominio::celulares::Plan) {
        let queda = self.mas_meses(fin(&ver(&self.base, A).await), 1).await;
        activada(&self.base, A, activacion(id, plan, 1, 3000, queda)).await;
    }
}

const QUEDA_EL_DOS: [&str; 6] = [
    "01|cambio_de_plan",
    "02|cambio_de_plan",
    "03|-",
    "04|cambio_de_plan",
    "05|cambio_de_plan",
    "06|salir",
];

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_13_al_activar_basico_queda_el_ultimo_que_uso_el_dueno(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    sembrar(&prueba).await;
    prueba.con_tres_celulares().await;
    let de_b = prueba.motivos(B).await;
    prueba.activar_un_mes(0xC1, Basico).await;
    assert_eq!(prueba.motivos(A).await, QUEDA_EL_DOS);
    assert_eq!(prueba.motivos(B).await, de_b, "se tocó otra bodega");
    for (n, cierre) in [
        (1, Some(Cierre::CambioDePlan)),
        (2, Some(Cierre::PlanSinVendedores)),
        (3, None),
        (4, Some(Cierre::PlanSinVendedores)),
        (5, Some(Cierre::PlanSinVendedores)),
    ] {
        let quien = prueba.base.sesion(&[n; 32]).await.unwrap();
        assert_eq!(quien.is_some(), cierre.is_none(), "{n}");
        let por_que = prueba.base.por_que_se_cerro(&[n; 32]).await.unwrap();
        assert_eq!(por_que, cierre, "{n}");
    }
    // El plan que se ve en la app es el nuevo.
    let lista = prueba.base.celulares(en(QUIEN_A, 2), &[3; 32]).await;
    let lista = lista.unwrap();
    assert_eq!((lista.celulares.len(), lista.tope), (1, 1));

    // Volver a Negocio no las reabre, y repetir lo de antes no cierra a quien ya entró.
    prueba.activar_un_mes(0xC2, Negocio).await;
    assert_eq!(prueba.motivos(A).await, QUEDA_EL_DOS);
    let entro = entrar(&prueba.base, en(VENDEDOR, 7), PIN_HASH, &[7; 32]).await;
    assert!(!entro.unwrap(), "volver a Negocio le devolvió el acceso");
    prueba.devolver_accesos_a_mano().await;
    for n in [7, 8] {
        let quien = en(VENDEDOR, n);
        let entro = entrar(&prueba.base, quien, PIN_HASH, &[n; 32]).await;
        assert!(entro.unwrap(), "{n}");
    }
    let antes = prueba.motivos(A).await;
    let pagos = ver(&prueba.base, A).await.pagos;
    let el_basico = pagos.iter().find(|p| p.plan == Basico).unwrap();
    let queda = comun::resumen::dia_numero(el_basico.hasta);
    let repetida = activacion(0xC1, Basico, 1, 3000, queda);
    let vista = activada(&prueba.base, A, repetida).await;
    assert_eq!(vista.bodega.plan, Negocio);
    assert_eq!(prueba.motivos(A).await, antes, "repetir cerró celulares");
    assert_eq!(prueba.abiertos().await, "3");
}

/// Activar en Negocio, o deshacer hacia Negocio, no cierra a nadie.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_13_al_quedar_en_negocio_no_se_cierra_nada(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    sembrar(&prueba).await;
    prueba.con_tres_celulares().await;
    let antes = prueba.motivos(A).await;
    assert_eq!(antes, ["01|-", "02|-", "03|-", "04|-", "05|-", "06|salir"]);
    prueba.activar_un_mes(0xC1, Negocio).await;
    prueba.activar_un_mes(0xC2, Negocio).await;
    deshecha(&prueba.base, A, 0xC2).await;
    deshecha(&prueba.base, A, 0xC1).await;
    assert_eq!(prueba.motivos(A).await, antes);
}

/// Deshacer también puede dejarla en Básico: pasa lo mismo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_13_al_volver_a_basico_deshaciendo_queda_uno(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    sembrar(&prueba).await;
    prueba.activar_un_mes(0xC1, Basico).await;
    prueba.activar_un_mes(0xC2, Negocio).await;
    prueba.con_tres_celulares().await;
    let vista = deshecha(&prueba.base, A, 0xC2).await;
    assert_eq!(vista.bodega.plan, Basico);
    assert_eq!(prueba.motivos(A).await, QUEDA_EL_DOS);
    // Deshacerla otra vez, ya en Negocio de nuevo, no cierra nada.
    prueba.activar_un_mes(0xC3, Negocio).await;
    prueba.devolver_accesos_a_mano().await;
    let entro = entrar(&prueba.base, en(VENDEDOR, 7), PIN_HASH, &[7; 32]).await;
    assert!(entro.unwrap());
    let antes = prueba.motivos(A).await;
    let vista = deshecha(&prueba.base, A, 0xC2).await;
    assert_eq!(vista.bodega.plan, Negocio);
    assert_eq!(prueba.motivos(A).await, antes);
}

/// Quien ya estaba en Básico sigue como estaba: ni renovar ni deshacer la renovación cierran nada. El
/// segundo celular se pone a mano, porque entrar cerraría el primero: así se nota si se cierra cualquiera
/// de los dos. Eran uno del vendedor y uno del dueño: en Básico ya no hay vendedores (023).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_13_renovar_basico_no_cierra_nada(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    sembrar(&prueba).await;
    prueba.activar_un_mes(0xC1, Basico).await;
    let entro = entrar(&prueba.base, en(QUIEN_A, 1), PIN_HASH, &[1; 32]).await;
    assert!(entro.unwrap());
    for con_otro in [false, true] {
        let mut abiertas = vec!["01|-"];
        if con_otro {
            prueba
                .abrir_a_mano(en(QUIEN_A, 2), 2, None, DIA, HORA)
                .await;
            abiertas.push("02|-");
        }
        let id = 0xC2 + u128::from(con_otro);
        prueba.activar_un_mes(id, Basico).await;
        assert_eq!(prueba.motivos(A).await, abiertas, "al renovar");
        let vista = deshecha(&prueba.base, A, id).await;
        assert_eq!(vista.bodega.plan, Basico);
        assert_eq!(prueba.motivos(A).await, abiertas, "al deshacer");
    }
}

/// Sin ningún celular abierto del dueño no queda ninguno: los demás son de vendedores, y en Básico no
/// hay (023). El que él había cerrado sigue cerrado, con su motivo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_13_sin_el_dueno_no_queda_ninguno(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    sembrar(&prueba).await;
    let otra = Quien {
        usuario: Uuid::from_u128(0xA3),
        ..QUIEN_A
    };
    let retirada = Quien {
        usuario: Uuid::from_u128(0xA4),
        ..QUIEN_A
    };
    for (quien, celular) in [(otra, "900000003"), (retirada, "900000004")] {
        prueba
            .sembrar_persona(A, quien.usuario, celular, "vendedor")
            .await;
    }
    prueba
        .sql(&format!(
            "UPDATE usuarios SET activo = false WHERE id = '{}'",
            retirada.usuario
        ))
        .await;
    for deshaciendo in [false, true] {
        prueba.sin_sesiones().await;
        if deshaciendo {
            prueba.activar_un_mes(0xC2, Negocio).await;
        }
        // Tras la primera vuelta, los tres quedaron sin acceso.
        prueba
            .sql(&format!(
                "UPDATE usuarios SET activo = true, por_plan = false WHERE id IN ('{}', '{}')",
                VENDEDOR.usuario, otra.usuario
            ))
            .await;
        for (quien, n, entro, usado) in [
            (VENDEDOR, 1, DIA, 3 * HORA),
            (otra, 2, 3 * DIA, HORA),
            (VENDEDOR, 3, 2 * DIA, 2 * HORA),
            (retirada, 4, 2 * DIA, 2 * MINUTO),
            (QUIEN_A, 5, 2 * DIA, MINUTO),
        ] {
            prueba
                .abrir_a_mano(en(quien, n), n, None, entro, usado)
                .await;
        }
        prueba.cerrar_en(5, "salir", prueba.ahora().await).await;
        if deshaciendo {
            deshecha(&prueba.base, A, 0xC2).await;
        } else {
            prueba.activar_un_mes(0xC1, Basico).await;
        }
        // La de quien ya no estaba tampoco servía: da igual cómo quede.
        let mut motivos = prueba.motivos(A).await;
        motivos.retain(|fila| !fila.starts_with("04"));
        let esperados = [
            "01|cambio_de_plan",
            "02|cambio_de_plan",
            "03|cambio_de_plan",
            "05|salir",
        ];
        assert_eq!(motivos, esperados, "deshaciendo: {deshaciendo}");
        for n in 1..=5 {
            assert!(prueba.base.sesion(&[n; 32]).await.unwrap().is_none(), "{n}");
        }
    }
}

/// Lo que los celulares cerrados ya habían vendido entra a nombre de quien lo vendió, con su hora y
/// sin marca, y repetirlo no lo guarda dos veces.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_13_lo_ya_vendido_en_los_que_se_cierran_entra_sin_marca(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    sembrar(&prueba).await;
    prueba.con_tres_celulares().await;
    let hechas: Vec<_> = [(0x91, 1), (0x92, 2), (0x95, 5)]
        .into_iter()
        .zip([90, 20, 1])
        .map(|((id, n), hace)| (id, n, comun::ventas::ahora() - hace * MINUTO))
        .collect();
    prueba.activar_un_mes(0xC1, Basico).await;
    assert_eq!(prueba.motivos(A).await, QUEDA_EL_DOS);

    let mut esperadas = Vec::new();
    for vez in 1..=2 {
        for &(id, n, hora) in &hechas {
            let pedida = DeVenta {
                hora,
                ..venta(id, &[otro(150)], YAPE)
            };
            let entrega = prueba.base.entrega(&[n; 32]).await.unwrap().unwrap();
            assert_eq!(entrega.apartado, None, "{n}: nadie le quitó el acceso");
            let relojes = Relojes {
                al_vender: pedida.hora,
                al_enviar: pedida.reloj,
                ahora: pedida.llega,
            };
            let vendio = prueba.base.quien_vendio(&entrega, relojes.calculada());
            let (quien, sesion) = vendio.await.unwrap();
            let cuando = situar(relojes, sesion, entrega.apartado).unwrap();
            let pedida = DeVenta {
                cuando: Cuando::Este(cuando),
                ..pedida
            };
            let vendido = vender(&prueba.base, quien, &pedida).await;
            assert_eq!(matches!(vendido, Vendido::Nueva(_)), vez == 1, "{n}");
            if vez == 1 {
                let persona = if n == 1 { "a1" } else { "a2" };
                let celular = if n == 5 { "d3" } else { "d1" };
                esperadas.push(format!("{id:x}|{persona}|{celular}|{hora}|{{}}|t"));
            }
        }
    }
    let columnas = "concat_ws('|', right(v.id::text, 2), right(v.usuario_id::text, 2),
                              right(v.dispositivo::text, 2),
                              round(extract(epoch FROM v.hora) * 1000)::bigint, v.marcas,
                              v.cierre IS NULL)";
    assert_eq!(prueba.de_las_ventas(A, columnas).await, esperadas);
}

/// Alguien entra en otro celular mientras se activa Básico, en cada orden: queda uno solo, y es del dueño.
/// Si él entró antes, es el que acaba de usar; si entra después, entra como siempre en Básico. El vendedor
/// que entró antes sale, y el que llega después ya no entra (023).
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_13_si_otro_entra_a_la_vez_tambien_queda_uno(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    sembrar(&prueba).await;
    let base = prueba.base_del_panel(2);
    let mut id = 0xC0;
    for deshaciendo in [false, true] {
        for (quien, entra_antes, queda, entra) in [
            (QUIEN_A, true, "09", true),
            (QUIEN_A, false, "09", true),
            (VENDEDOR, true, "03", true),
            (VENDEDOR, false, "03", false),
        ] {
            let que = format!("{quien:?}, antes: {entra_antes}, deshaciendo: {deshaciendo}");
            prueba.sin_sesiones().await;
            if deshaciendo {
                id += 1;
                prueba.activar_un_mes(id, Basico).await;
            }
            id += 1;
            let queda_hasta = prueba.mas_meses(fin(&ver(&prueba.base, A).await), 1).await;
            let pedida = activacion(id, Basico, 1, 3000, queda_hasta);
            if deshaciendo {
                prueba.activar_un_mes(id, Negocio).await;
            }
            prueba.devolver_accesos_a_mano().await;
            for (quien, n, celular, usado) in [(QUIEN_A, 3, 2, 2 * HORA), (VENDEDOR, 5, 3, HORA)] {
                prueba
                    .abrir_a_mano(en(quien, celular), n, None, DIA, usado)
                    .await;
            }
            let turnos = [entra_antes, !entra_antes];
            let salen = en_ese_orden(&prueba, A, turnos, |_, entra| {
                let base = base.clone();
                async move {
                    if entra {
                        let entrada = Entrada {
                            quien: en(quien, 9),
                            pin_hash: PIN_HASH,
                            huella: &[9; 32],
                            modelo: None,
                            cerrar: None,
                            cerrar_los_demas: false,
                        };
                        let entro = base.abrir_sesion(entrada).await;
                        return entro
                            .map(|sale| sale == Apertura::Abierta { cerrados: 0 })
                            .map_err(|e| motivo(&e));
                    }
                    let quien = comun::panel::EJEMPLO;
                    if deshaciendo {
                        let deshecha = base.deshacer(desde(quien), A, pedida.id).await;
                        return deshecha
                            .map(|sale| comun::panel::que_paso_al_deshacer(&sale) == "lista")
                            .map_err(|e| motivo(&e));
                    }
                    let activada = base.activar(desde(quien), A, pedida).await;
                    activada
                        .map(|sale| matches!(sale, Activada::Lista(_)))
                        .map_err(|e| motivo(&e))
                }
            })
            .await;
            assert_eq!(salen, turnos.map(|es_el| Ok(!es_el || entra)), "{que}");
            assert_eq!(prueba.abiertos().await, "1", "{que}");
            let abierta = format!("{DE_A} AND cerrada_en IS NULL");
            assert_eq!(prueba.sesiones(&abierta).await, [queda], "{que}");
            // De vuelta en Negocio, para la que sigue.
            if !deshaciendo {
                deshecha(&prueba.base, A, id).await;
            } else {
                deshecha(&prueba.base, A, id - 1).await;
            }
        }
    }
}
