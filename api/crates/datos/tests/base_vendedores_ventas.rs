//! Las ventas de quien perdió el acceso, y quién las entregó, contra PostgreSQL (spec 023, CA-6, CA-7 y
//! CA-9, en lo que no depende de la ruta). Los valores salen de «Quitar», «Al cambiar de plan» y «Al
//! guardar» de `contrato/valores.md`, y los de las horas, de la 014.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::celulares::{DIA, HORA, MINUTO, entrar};
use comun::codigos::{CODIGO, en};
use comun::panel::{activacion, activada, deshecha, fin, ver};
use comun::vendedores::{
    COMO_MARIA, DE_QUIEN, MARIA, PIDE_A, dar_codigo, enviar, listo, quitado, quitar,
};
use comun::ventas::{YAPE, ahora, entregar_en, otro, venta};
use comun::{A, DUENO_B, PIN_HASH, Prueba, QUIEN_A, preparar, sin_permiso};
use datos::{Quien, Vendido};
use dominio::celulares::Plan::{Basico, Negocio};
use sqlx::AssertSqlSafe;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use uuid::Uuid;

impl Prueba {
    /// Las ventas de A: quién vendió, quién envió y con qué marcas.
    async fn de_quien(&self) -> Vec<String> {
        self.de_las_ventas(A, DE_QUIEN).await
    }

    /// Como si a María la hubieran quitado hace ese tiempo.
    async fn quitada_hace(&self, tiempo: i64) {
        self.sql(&format!(
            "UPDATE sesiones SET cerrada_en = cerrada_en - {tiempo} * interval '1 millisecond',
                                 apartada_en = apartada_en - {tiempo} * interval '1 millisecond'
              WHERE usuario_id = '{MARIA}' AND motivo_cierre = 'retirado'"
        ))
        .await;
    }

    /// Un mes más en ese plan.
    async fn un_mes(&self, id: u128, plan: dominio::celulares::Plan) {
        let queda = self.mas_meses(fin(&ver(&self.base, A).await), 1).await;
        activada(&self.base, A, activacion(id, plan, 1, 3000, queda)).await;
    }
}

/// Sus 8 ventas por enviar entran una vez, marcadas y a su nombre: 5 de antes de que la quitaran y 3 de
/// después. La 9, hecha más de 3 días después, no entra.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_las_ocho_por_enviar_entran_una_vez_marcadas_y_a_su_nombre(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_maria().await;
    let base = &prueba.base;
    prueba
        .abrir_a_mano(en(COMO_MARIA, 1), 1, None, 20 * DIA, HORA)
        .await;
    quitado(quitar(base, PIDE_A, MARIA).await);
    prueba.quitada_hace(5 * DIA).await;
    let quitada = ahora() - 5 * DIA;
    let horas = [
        -5 * HORA,
        -4 * HORA,
        -3 * HORA,
        -2 * HORA,
        -HORA,
        HORA,
        DIA,
        3 * DIA - HORA,
    ]
    .map(|desde| quitada + desde);
    let mut esperadas = Vec::new();
    for vez in 1..=2 {
        for (id, hora) in (0x91..).zip(horas) {
            let vendido = enviar(base, 1, id, hora).await;
            if vez == 1 {
                assert!(matches!(vendido, Vendido::Nueva(_)), "{id:x}: {vendido:?}");
                esperadas.push(format!("{id:x}|a2|-|{{tras_un_cierre}}"));
            } else {
                let repetida = matches!(vendido, Vendido::Repetida { .. });
                assert!(repetida, "{id:x}: {vendido:?}");
            }
        }
    }
    assert_eq!(prueba.de_quien().await, esperadas);
    let tarde = enviar(base, 1, 0x99, quitada + 3 * DIA + HORA).await;
    assert_eq!(tarde, Vendido::FueraDePlazo);
    assert_eq!(prueba.de_quien().await, esperadas);
    // Con ese token no recibe nada.
    let entrega = base.entrega(&[1; 32]).await.unwrap().unwrap();
    assert!(!entrega.abierta());
    assert_eq!(entrega.quien, en(COMO_MARIA, 1));
}

/// Lo que María vendió antes de que la quitaran, si lo envía el dueño con su sesión abierta en ese celular,
/// entra sin marca: manda la sesión que envía. Queda a nombre de ella, y dice que lo entregó él.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_lo_de_antes_que_envia_el_dueno_entra_sin_marca(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_maria().await;
    let base = &prueba.base;
    prueba
        .abrir_a_mano(en(COMO_MARIA, 1), 1, None, 20 * DIA, HORA)
        .await;
    quitado(quitar(base, PIDE_A, MARIA).await);
    prueba.quitada_hace(2 * HORA).await;
    prueba.abrir_a_mano(en(QUIEN_A, 1), 2, None, HORA, 0).await;
    let entrega = base.entrega(&[2; 32]).await.unwrap().unwrap();
    assert_eq!(entrega.apartado, None);
    for (id, hace) in [
        // De ella, antes de que la quitaran.
        (0x91, 3 * HORA),
        // De ella, después: el celular seguía sin internet.
        (0x92, 90 * MINUTO),
        // De él, con su propia sesión.
        (0x93, 10 * MINUTO),
    ] {
        let vendido = enviar(base, 2, id, ahora() - hace).await;
        assert!(matches!(vendido, Vendido::Nueva(_)), "{id:x}: {vendido:?}");
    }
    let quedan = ["91|a2|a1|{}", "92|a2|a1|{tras_un_cierre}", "93|a1|-|{}"];
    assert_eq!(prueba.de_quien().await, quedan);
}

/// Al devolverle el acceso, lo que llega con un token de antes entra marcado, y lo que hace al volver a
/// entrar, no.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_lo_de_un_token_de_antes_entra_marcado(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_maria().await;
    let base = &prueba.base;
    for n in [1, 2] {
        prueba
            .abrir_a_mano(en(COMO_MARIA, n), n, None, 20 * DIA, HORA)
            .await;
    }
    // Del 2 ya había salido ella misma: ese token también queda marcado.
    prueba
        .cerrar_en(2, "salir", prueba.ahora().await - HORA)
        .await;
    quitado(quitar(base, PIDE_A, MARIA).await);
    listo(dar_codigo(base, PIDE_A, MARIA, &CODIGO).await);
    let entro = entrar(base, en(COMO_MARIA, 3), PIN_HASH, &[3; 32]).await;
    assert!(entro.unwrap());
    for (n, id, hace) in [(1, 0x91, 2 * HORA), (2, 0x92, 2 * HORA), (3, 0x93, 0)] {
        let vendido = enviar(base, n, id, ahora() - hace).await;
        assert!(matches!(vendido, Vendido::Nueva(_)), "{n}: {vendido:?}");
    }
    let quedan = [
        "91|a2|-|{tras_un_cierre}",
        "92|a2|-|{tras_un_cierre}",
        "93|a2|-|{}",
    ];
    assert_eq!(prueba.de_quien().await, quedan);
}

/// «Negocio → Básico», activando y deshaciendo: lo que ya vendió entra sin marca; lo hecho hasta 3 días
/// después, marcado. Si después el dueño la quita, desde ahí todo va marcado.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_lo_vendido_antes_de_bajar_de_plan_entra_sin_marca(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_maria().await;
    prueba.hoy_en_lima().await;
    let base = &prueba.base;
    for (vuelta, deshaciendo) in [(0, false), (1, true)] {
        prueba.devolver_accesos_a_mano().await;
        if deshaciendo {
            prueba.un_mes(0xC2, Negocio).await;
        }
        let n = 1 + vuelta;
        prueba
            .abrir_a_mano(en(COMO_MARIA, n), n, None, 20 * DIA, HORA)
            .await;
        if deshaciendo {
            deshecha(base, A, 0xC2).await;
        } else {
            prueba.un_mes(0xC1, Basico).await;
        }
        // Como si hubiera bajado hace un día.
        prueba
            .sql(&format!(
                "UPDATE sesiones SET cerrada_en = cerrada_en - interval '1 day'
                  WHERE usuario_id = '{MARIA}' AND motivo_cierre = 'cambio_de_plan'
                    AND cerrada_en > now() - interval '12 hours'"
            ))
            .await;
        let entrega = base.entrega(&[n; 32]).await.unwrap().unwrap();
        assert_eq!(entrega.apartado, None, "deshaciendo: {deshaciendo}");
        assert!(!entrega.abierta());
        let grupo = 0x90 + 0x10 * u128::from(vuelta);
        for (id, hace) in [(1, DIA + HORA), (2, HORA)] {
            let vendido = enviar(base, n, grupo + id, ahora() - hace).await;
            assert!(matches!(vendido, Vendido::Nueva(_)), "{vendido:?}");
        }
        quitado(quitar(base, PIDE_A, MARIA).await);
        let vendido = enviar(base, n, grupo + 3, ahora() - DIA - HORA).await;
        assert!(matches!(vendido, Vendido::Nueva(_)), "{vendido:?}");
    }
    let quedan = [
        "91|a2|-|{}",
        "92|a2|-|{tras_un_cierre}",
        "93|a2|-|{tras_un_cierre}",
        "a1|a2|-|{}",
        "a2|a2|-|{tras_un_cierre}",
        "a3|a2|-|{tras_un_cierre}",
    ];
    assert_eq!(prueba.de_quien().await, quedan);
}

// --- Quién la entregó ---

/// `entrego_id` se llena solo si quien la envía no es quien vendió. Repetirla desde otra sesión se reconoce
/// y no cambia lo guardado. No sale en el detalle ni en la lista.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_quien_entrego_se_guarda_solo_si_es_otro(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_maria().await;
    let base = &prueba.base;
    let (dueno, maria) = (QUIEN_A.usuario, MARIA);
    let pedidas: Vec<_> = (0x91..0x95)
        .map(|id| venta(id, &[otro(150)], YAPE))
        .collect();
    let mandar = async |cual: usize, quien: Quien, entrego: Uuid| {
        let mut escritura = base.escribir(A).await.unwrap();
        let sale = entregar_en(&mut escritura, quien, entrego, &pedidas[cual]).await;
        let sale = sale.unwrap();
        if matches!(sale, Vendido::Nueva(_)) {
            escritura.confirmar().await.unwrap();
        }
        sale
    };
    for (cual, quien, entrego) in [
        (0, QUIEN_A, dueno),
        (1, COMO_MARIA, maria),
        (2, COMO_MARIA, dueno),
        (3, QUIEN_A, maria),
    ] {
        let sale = mandar(cual, quien, entrego).await;
        assert!(matches!(sale, Vendido::Nueva(_)), "{sale:?}");
    }
    let quedan = ["91|a1|-|{}", "92|a2|-|{}", "93|a2|a1|{}", "94|a1|a2|{}"];
    assert_eq!(prueba.de_quien().await, quedan);
    for (cual, entrego) in [(1, dueno), (2, maria)] {
        let sale = mandar(cual, COMO_MARIA, entrego).await;
        assert!(matches!(sale, Vendido::Repetida { .. }), "{sale:?}");
    }
    assert_eq!(prueba.de_quien().await, quedan);
}

/// Lo que la base no deja: que la haya entregado quien la vendió, alguien de otra bodega o nadie conocido;
/// ni cambiarlo después. Pasa desde la 0020: son sus reglas, no el código.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_la_base_cuida_quien_entrego(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    prueba.sembrar_con_maria().await;
    let agregar = async |entrego: Uuid| {
        let mut tx = prueba.tienda.begin().await.unwrap();
        let orden = format!(
            "SELECT set_config('app.bodega_id', '{A}', true);
             INSERT INTO ventas (bodega_id, id, usuario_id, dispositivo, medio, monto_exacto, redondeo,
                                 total, total_declarado, hora_celular, reloj_celular, hora, marcas,
                                 version, entrego_id)
             VALUES ('{A}', gen_random_uuid(), '{MARIA}', gen_random_uuid(), 'yape_plin', 150, 0, 150, 150,
                     now(), now(), now(), '{{}}', 2, '{entrego}')"
        );
        let sale = sqlx::raw_sql(AssertSqlSafe(orden)).execute(&mut *tx).await;
        tx.rollback().await.unwrap();
        sale.map(|_| ()).map_err(|e| {
            let base = e.into_database_error().unwrap();
            base.constraint().unwrap_or_default().to_owned()
        })
    };
    assert_eq!(agregar(QUIEN_A.usuario).await, Ok(()));
    for (entrego, regla) in [
        (MARIA, "ventas_entrego_check"),
        (DUENO_B, "ventas_entrego_fkey"),
        (Uuid::from_u128(0x404), "ventas_entrego_fkey"),
    ] {
        assert_eq!(agregar(entrego).await, Err(regla.to_owned()));
    }
    let cambiar = sqlx::query("UPDATE ventas SET entrego_id = NULL");
    assert!(sin_permiso(cambiar.execute(&prueba.tienda).await));
}
