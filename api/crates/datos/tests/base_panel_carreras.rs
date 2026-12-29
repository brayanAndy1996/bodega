//! Spec 020, CA-12: activar y deshacer a la vez, contra PostgreSQL. Dos pestañas, dos administradores
//! o un pedido que se repite porque no llegó la respuesta. Un error de la base, como un interbloqueo,
//! hace fallar la prueba. Al terminar cada una, `Saldos` compara cada bodega con su libro.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::panel::{
    EJEMPLO, OTRO_ADMINISTRADOR, activacion, activada, desde, deshecha, fin, que_paso,
    que_paso_al_deshacer, ver,
};
use comun::{A, B, Prueba, a_la_vez, en_ese_orden, preparar};
use datos::{Activacion, Activada, Base, ConPagos, Deshecha, QuienAdministra, motivo};
use dominio::celulares::Plan::{Basico, Negocio};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use sqlx::{AssertSqlSafe, Connection};
use tokio::task::JoinSet;
use uuid::Uuid;

/// Lo que se hace a la vez, en la bodega A.
#[derive(Clone, Copy, Debug)]
enum Pedido {
    Activa(Activacion),
    Deshace(u128),
}

/// Lo pedido y la bodega como la vio quien lo pidió, si entró. El error dice su código de PostgreSQL:
/// `40P01` es un interbloqueo.
async fn hacer(base: Base, quien: QuienAdministra, pedido: Pedido) -> (String, Option<ConPagos>) {
    let falla = |error: datos::Error| (motivo(&error), None);
    match pedido {
        Pedido::Activa(activacion) => match base.activar(desde(quien), A, activacion).await {
            Ok(Activada::Lista(vista)) => ("lista".to_owned(), Some(vista)),
            Ok(otra) => (que_paso(&otra).to_owned(), None),
            Err(error) => falla(error),
        },
        Pedido::Deshace(id) => match base.deshacer(desde(quien), A, Uuid::from_u128(id)).await {
            Ok(Deshecha::Lista(vista)) => ("lista".to_owned(), Some(vista)),
            Ok(otra) => (que_paso_al_deshacer(&otra).to_owned(), None),
            Err(error) => falla(error),
        },
    }
}

/// Uno detrás de otro, con los dos esperando a la vez el candado de la bodega.
async fn uno_y_otro(prueba: &Prueba, pedidos: [Pedido; 2]) -> [String; 2] {
    let base = prueba.base_del_panel(2);
    en_ese_orden(prueba, A, pedidos, |_, pedido| {
        let sale = hacer(base.clone(), EJEMPLO, pedido);
        async move { sale.await.0 }
    })
    .await
}

impl Prueba {
    /// `activaciones deshechas` que hay en el libro.
    async fn filas(&self) -> String {
        self.texto(
            "SELECT concat_ws(' ', count(*) FILTER (WHERE deshace IS NULL), count(deshace))
               FROM pagos_suscripcion",
        )
        .await
    }

    async fn todo_cuadra(&self) {
        let vacio = Vec::<String>::new();
        assert_eq!(self.suscripciones_que_no_cuadran().await, vacio);
        self.bitacora_y_libro_cuadran().await;
    }
}

/// Hoy es el día número `.0`, y la prueba de A acaba el `.1`.
async fn sembrar(prueba: &Prueba) -> (i64, i64) {
    prueba.sembrar().await;
    prueba.sembrar_administradores().await;
    let hoy = prueba.hoy_en_lima().await;
    (hoy, hoy + 16)
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_veinte_iguales_a_la_vez_son_un_solo_pago(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    let (_, fin_de_prueba) = sembrar(&prueba).await;
    let queda = prueba.mas_meses(fin_de_prueba, 1).await;
    let base = prueba.base_del_panel(20);
    let activa = Pedido::Activa(activacion(0xC1, Basico, 1, 3000, queda));
    let salen = a_la_vez(&prueba, A, vec![activa; 20], |_, pedido| {
        hacer(base.clone(), EJEMPLO, pedido)
    })
    .await;
    for (sale, vista) in salen {
        assert_eq!(sale, "lista");
        assert_eq!(fin(&vista.unwrap()), queda);
    }
    assert_eq!(prueba.filas().await, "1 0");

    let salen = a_la_vez(&prueba, A, vec![Pedido::Deshace(0xC1); 20], |_, pedido| {
        hacer(base.clone(), EJEMPLO, pedido)
    })
    .await;
    for (sale, vista) in salen {
        assert_eq!(sale, "lista");
        assert_eq!(fin(&vista.unwrap()), fin_de_prueba);
    }
    assert_eq!(prueba.filas().await, "1 1");
    prueba.todo_cuadra().await;
}

/// Dos pestañas que vieron lo mismo: entra la que llega primero, sea cual sea.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_dos_pestanas_con_lo_mismo_a_la_vista(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let (_, fin_de_prueba) = sembrar(&prueba).await;
    let uno = prueba.mas_meses(fin_de_prueba, 1).await;
    let dos = prueba.mas_meses(fin_de_prueba, 2).await;
    let basico = |id| Pedido::Activa(activacion(id, Basico, 1, 3000, uno));
    let negocio = |id| Pedido::Activa(activacion(id, Negocio, 2, 10_000, dos));
    let mut id = 0x100;
    for (a, b, plan, queda) in [
        (basico(0xC1), basico(0xC2), Basico, uno),
        (basico(0xC3), negocio(0xC4), Basico, uno),
        (negocio(0xC5), basico(0xC6), Negocio, dos),
    ] {
        let salen = uno_y_otro(&prueba, [a, b]).await;
        assert_eq!(salen, ["lista", "cambiada"], "{a:?}, {b:?}");
        let vista = ver(&prueba.base, A).await;
        assert_eq!((vista.bodega.plan, fin(&vista)), (plan, queda));
        id = vista.al_deshacer.unwrap().activacion.as_u128();
        deshecha(&prueba.base, A, id).await;
    }
    assert_eq!(id, 0xC5);
    // El mismo identificador con dos montos: vale el primero, y al otro se le dice.
    let monto = |monto| Pedido::Activa(activacion(0xC7, Basico, 1, monto, uno));
    let salen = uno_y_otro(&prueba, [monto(3000), monto(5000)]).await;
    assert_eq!(salen, ["lista", "ya guardada"]);
    prueba.todo_cuadra().await;
}

/// Activar y deshacer cruzados, en cada orden: el segundo se entera de lo que hizo el primero.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_activar_y_deshacer_cruzados(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let (_, fin_de_prueba) = sembrar(&prueba).await;
    let uno = prueba.mas_meses(fin_de_prueba, 1).await;
    let encima = prueba.mas_meses(uno, 1).await;
    let pago = activacion(0xC1, Basico, 1, 3000, uno);
    activada(&prueba.base, A, pago).await;
    let otra = Pedido::Activa(activacion(0xC2, Negocio, 1, 5000, encima));

    // Ya hay una más nueva: la que se quería deshacer no es la última.
    let salen = uno_y_otro(&prueba, [otra, Pedido::Deshace(0xC1)]).await;
    assert_eq!(salen, ["lista", "cambiada"]);
    let vista = deshecha(&prueba.base, A, 0xC2).await;
    assert_eq!((vista.bodega.plan, fin(&vista)), (Basico, uno));

    // Ya no parte de donde se vio.
    let tarde = Pedido::Activa(activacion(0xC3, Negocio, 1, 5000, encima));
    let salen = uno_y_otro(&prueba, [Pedido::Deshace(0xC1), tarde]).await;
    assert_eq!(salen, ["lista", "cambiada"]);

    // Se repite la activación que alguien deshace: no revive, llegue antes o después.
    let vista = ver(&prueba.base, A).await;
    assert_eq!((vista.bodega.plan, fin(&vista)), (Negocio, fin_de_prueba));
    let cuatro = Pedido::Activa(activacion(0xC4, Basico, 1, 3000, uno));
    let salen = uno_y_otro(&prueba, [cuatro, Pedido::Deshace(0xC4)]).await;
    assert_eq!(salen, ["lista", "lista"]);
    let salen = uno_y_otro(&prueba, [Pedido::Deshace(0xC4), cuatro]).await;
    assert_eq!(salen, ["lista", "lista"]);
    assert_eq!(fin(&ver(&prueba.base, A).await), fin_de_prueba);
    // Y al revés: deshacer una que todavía no llegó no la encuentra.
    let cinco = Pedido::Activa(activacion(0xC5, Basico, 1, 3000, uno));
    let salen = uno_y_otro(&prueba, [Pedido::Deshace(0xC5), cinco]).await;
    assert_eq!(salen, ["no es suya", "lista"]);
    prueba.todo_cuadra().await;
}

/// Cien rondas de dos administradores que vieron lo mismo: dos activaciones distintas, una de ellas
/// repetida, y deshacer la última. En cada ronda pasa una sola cosa, y `plan` y `pago_hasta` son los de
/// la última fila sin deshacer.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_cien_rondas_a_la_vez_dejan_la_ultima_sin_deshacer(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = preparar(conexion);
    let (hoy, fin_de_prueba) = sembrar(&prueba).await;
    let base = prueba.base_del_panel(4);
    // Lo que vale, de la más vieja a la más nueva: plan y hasta cuándo.
    let mut valen = vec![(Negocio, fin_de_prueba, 0)];
    let mut gano = [0; 3];
    for ronda in 0..100_u128 {
        // Lejos del tope: aquí no se prueba.
        while valen.last().unwrap().1 > hoy + 400 {
            let (_, _, id) = valen.pop().unwrap();
            deshecha(&prueba.base, A, id).await;
        }
        let (_, visto, ultima) = *valen.last().unwrap();
        let [uno, dos] = [
            prueba.mas_meses(visto, 1).await,
            prueba.mas_meses(visto, 2).await,
        ];
        let (id_uno, id_dos) = (0x1000 + ronda * 2, 0x1001 + ronda * 2);
        let basico = Pedido::Activa(activacion(id_uno, Basico, 1, 3000, uno));
        let negocio = Pedido::Activa(activacion(id_dos, Negocio, 2, 10_000, dos));
        let mut pedidos = vec![(0, basico), (1, negocio), (0, basico)];
        if ultima != 0 {
            pedidos.push((2, Pedido::Deshace(ultima)));
        }
        // Que no salga siempre primero el mismo.
        let cuantos = pedidos.len();
        pedidos.rotate_left(usize::try_from(ronda).unwrap() % cuantos);
        let hacer = |_, (cual, pedido): (usize, Pedido)| {
            let quien = if cual == 0 {
                EJEMPLO
            } else {
                OTRO_ADMINISTRADOR
            };
            let sale = hacer(base.clone(), quien, pedido);
            async move { (cual, sale.await.0) }
        };
        // La mitad de las rondas, todos en la fila; la otra mitad, como caigan.
        let salen = if ronda % 2 == 0 {
            a_la_vez(&prueba, A, pedidos, hacer).await
        } else {
            let mut tareas = JoinSet::new();
            for pedido in pedidos {
                tareas.spawn(hacer(base.clone(), pedido));
            }
            tareas.join_all().await
        };
        let mut entraron: Vec<_> = salen
            .iter()
            .filter(|(_, sale)| sale == "lista")
            .map(|(cual, _)| *cual)
            .collect();
        entraron.dedup();
        entraron.sort_unstable();
        entraron.dedup();
        assert_eq!(entraron.len(), 1, "ronda {ronda}: {salen:?}");
        let resto = salen.iter().filter(|(_, sale)| sale != "lista");
        for (_, sale) in resto {
            assert_eq!(sale, "cambiada", "ronda {ronda}: {salen:?}");
        }
        gano[entraron[0]] += 1;
        match entraron[0] {
            0 => valen.push((Basico, uno, id_uno)),
            1 => valen.push((Negocio, dos, id_dos)),
            _ => {
                valen.pop();
            }
        }
        let (plan, queda, _) = *valen.last().unwrap();
        let vista = ver(&prueba.base, A).await;
        assert_eq!((vista.bodega.plan, fin(&vista)), (plan, queda), "{ronda}");
        prueba.todo_cuadra().await;
    }
    // Si nunca ganara alguno, la prueba no probaría su lado.
    assert!(gano.iter().all(|veces| *veces >= 5), "{gano:?}");
}

/// El candado es de una sola bodega: con A tomada, B se activa y se deshace.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_una_bodega_no_espera_a_otra(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = preparar(conexion);
    let (_, fin_de_prueba) = sembrar(&prueba).await;
    let uno = prueba.mas_meses(fin_de_prueba, 1).await;
    let mut candado = prueba.directa("mb_migra").await;
    let tomar = format!("BEGIN; SELECT id FROM bodegas WHERE id = '{A}' FOR UPDATE");
    sqlx::raw_sql(AssertSqlSafe(tomar))
        .execute(&mut candado)
        .await
        .unwrap();
    let plazo = std::time::Duration::from_secs(10);
    let en_b = async {
        activada(&prueba.base, B, activacion(0xC1, Basico, 1, 3000, uno)).await;
        deshecha(&prueba.base, B, 0xC1).await
    };
    let vista = tokio::time::timeout(plazo, en_b).await;
    assert_eq!(fin(&vista.expect("B esperó a A")), fin_de_prueba);
    candado.close().await.unwrap();
}
