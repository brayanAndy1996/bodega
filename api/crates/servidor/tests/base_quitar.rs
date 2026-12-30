//! Spec 023: qué pasa con una persona, sus celulares y lo que vendió cuando le quitan el acceso, se lo devuelven o
//! la bodega cambia de plan, y qué cierra «Salir» (`contrato/valores.md`, «Quitar», «Al cambiar de plan» y
//! «Salir»; CA-5 a CA-7, CA-9 y CA-12). Lo que se cruza está en `base_mientras_lo_quitan.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use axum::Router;
use comun::panel::*;
use comun::pin::*;
use comun::solo_ver::SOLO_VER;
use comun::vendedores::*;
use comun::*;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

const DUENO: &str = "900000001";
const M: (&str, &str) = ("María", MARIA);
const R: (&str, &str) = ("Rosa", ROSA);
const HORA: i64 = 60 * MINUTO;
const LECHE: u32 = 1;
const CLIENTA: u32 = 1;

/// La bodega 1, de hace 90 días y en Negocio, con María (1), Rosa (2), 24 leches y una clienta. Da el servidor, el
/// token del dueño, que está en el celular 1, y la hora de la que parte la prueba.
async fn bodega(prueba: &Prueba) -> (Router, String, i64) {
    let dueno = prueba.bodega_al_dia(1).await;
    prueba.con_vendedor(1, 1, M).await;
    prueba.con_vendedor(1, 2, R).await;
    let suya = bodega_id(1);
    prueba
        .producto(&suya, &id(LECHE), "96385074", "Leche", "unidad", 450)
        .await;
    prueba
        .mover(&suya, &id(LECHE), "correccion", "conteo", 24)
        .await;
    prueba
        .cliente(&suya, CLIENTA, "Clienta inventada", None)
        .await;
    let ya = reloj();
    prueba.anotado_a_las(ya - 89 * DIA).await;
    (prueba.servidor(CLAVE), dueno, ya)
}

/// La sesión `n` de esa persona, en el celular `a`, desde hace 10 días.
async fn entro(prueba: &Prueba, celular: &str, a: u32, n: u32, ya: i64) -> String {
    let abierta = Abierta {
        n,
        celular,
        aparato: a,
        modelo: Some(modelo(a)),
        entro: ya - 10 * DIA + i64::from(n) * MINUTO,
        usado: ya - HORA,
    };
    prueba.abrir(&abierta).await
}

fn una_leche(hora: i64) -> Value {
    hecha_a_las(venta(&[linea(LECHE, 1, 450)], yape(), 450), hora)
}

/// Hace como si a María la hubieran quitado, o la bodega hubiera bajado de plan, hace ese tiempo.
async fn hace_ese_tiempo(prueba: &Prueba, celular: &str, ms: i64) {
    prueba
        .sql(&format!(
            "UPDATE sesiones s SET cerrada_en = cerrada_en - {ms} * interval '1 ms',
                    apartada_en = apartada_en - {ms} * interval '1 ms'
               FROM usuarios u
              WHERE u.bodega_id = s.bodega_id AND u.id = s.usuario_id AND u.celular = '{celular}'"
        ))
        .await;
}

/// Quién quedó como que hizo la venta `v`, y con qué marcas.
async fn quien_y_marcas(prueba: &Prueba, v: u32) -> (String, String) {
    let quedo = prueba.quedo(v).await.unwrap();
    (quedo.persona, quedo.marcas.join(","))
}

// --- CA-6 ---

/// «Quitar», fila por fila: la persona, sus sesiones, su código. Los demás siguen igual, y quitarla otra vez no
/// cambia nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_quitar_fila_por_fila(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, ya) = bodega(&prueba).await;
    let abiertas = [
        entro(&prueba, MARIA, 2, 12, ya).await,
        entro(&prueba, MARIA, 3, 13, ya).await,
    ];
    let de_antes = entro(&prueba, MARIA, 4, 14, ya).await;
    prueba.cerrada(14, "salir", ya - 5 * DIA).await;
    let del_otro = entro(&prueba, MARIA, 5, 15, ya).await;
    prueba
        .cerrada(15, "cerrado_por_el_dueno", ya - 4 * DIA)
        .await;
    prueba
        .sql(&format!(
            "UPDATE sesiones SET apartada_en = cerrada_en WHERE id = '{}'",
            sesion_id(15)
        ))
        .await;
    // Rosa usa el celular 3 después de María, y tiene su código.
    let rosa = entro(&prueba, ROSA, 3, 23, ya).await;
    dar_codigo(&app, &dueno, 1).await.json(201);
    dar_codigo(&app, &dueno, 2).await.json(201);
    // Lo que ya hizo: una venta fiada, su pago y una anulación.
    let fiada = venta(&[linea(LECHE, 1, 450)], fiado(CLIENTA), 450);
    vender(&app, &abiertas[0], 1, fiada).await.json(201);
    pagar(&app, &abiertas[0], CLIENTA, 1, 100, "efectivo")
        .await
        .json(201);
    vender(&app, &abiertas[0], 2, una_leche(ya)).await.json(201);
    anular(&app, &abiertas[0], 2).await.json(201);
    let hecho = [
        prueba.libro().await,
        prueba.cuentas_de_clientes().await,
        prueba.ventas().await,
        prueba.anulaciones().await,
    ];

    let r = quitar(&app, &dueno, 1).await;
    let usado =
        "SELECT max(floor(extract(epoch FROM usada_en) * 1000)::bigint)::text FROM sesiones s
                   JOIN usuarios u ON u.id = s.usuario_id WHERE u.celular = '900000002'";
    let usado: i64 = prueba.filas(usado).await[0].parse().unwrap();
    let sin_acceso = json!({
        "id": vendedor_id(1), "nombre": "María", "celular": MARIA, "estado": "sin_acceso",
        "codigo_vence": null, "usado": usado,
    });
    assert_eq!(r.json(200), sin_acceso);
    // El PIN y el nombre no se borran.
    assert_eq!(prueba.acceso_de(1).await, "f|f|t|f");
    assert_eq!(prueba.acceso_de(2).await, "t|f|t|t", "Rosa");
    assert_eq!(
        prueba.sesiones_de(MARIA).await,
        [
            "2|retirado|t",
            "3|retirado|t",
            "4|salir|t",
            "5|cerrado_por_el_dueno|t"
        ]
    );
    // Las ya cerradas conservan su hora.
    let horas = "SELECT string_agg((round(extract(epoch FROM cerrada_en) * 1000)::bigint)::text, ',' ORDER BY id)
                   FROM sesiones WHERE id IN ('5e510000-0000-4000-8000-000000000014',
                                              '5e510000-0000-4000-8000-000000000015')";
    let esperadas = format!("{},{}", ya - 5 * DIA, ya - 4 * DIA);
    assert_eq!(prueba.filas(horas).await, [esperadas]);
    for token in &abiertas {
        assert_eq!(listar(&app, token).await.par(), RETIRADO);
    }
    assert_eq!(listar(&app, &de_antes).await.par(), SESION_CERRADA);
    // Ese motivo, como hasta hoy, solo se le dice a quien sigue con acceso.
    assert_eq!(listar(&app, &del_otro).await.par(), SESION_CERRADA);
    let r = entrar_con(&app, (MARIA, PIN), 2, json!({})).await;
    assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    // Los demás, igual; también en el celular que compartían.
    for token in [&dueno, &rosa] {
        listar(&app, token).await.json(200);
    }
    assert_eq!(prueba.sesiones_de(ROSA).await, ["3|-|f"]);
    assert_eq!(
        hecho,
        [
            prueba.libro().await,
            prueba.cuentas_de_clientes().await,
            prueba.ventas().await,
            prueba.anulaciones().await,
        ],
        "lo que ya hizo queda a su nombre"
    );
    let anotado = prueba.anotado_de_vendedores().await;
    assert_eq!(anotado.last().unwrap(), "vendedor_quitado|900000001|1");

    let antes = prueba.foto(None).await;
    assert_eq!(quitar(&app, &dueno, 1).await.json(200), sin_acceso);
    assert_eq!(prueba.foto(None).await, antes, "otra vez no cambia nada");
    let lista = como_estan(&ver_vendedores(&app, &dueno).await);
    assert_eq!(lista, ["Rosa|con_acceso", "María|sin_acceso"]);
}

/// Sus ocho ventas por enviar entran una vez, marcadas y a su nombre: también las de un día que ya había salido, y
/// las que hizo sin internet después de que la quitaran, hasta 3 días. Ella no recibe datos.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_sus_ocho_ventas_por_enviar(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, ya) = bodega(&prueba).await;
    let maria = entro(&prueba, MARIA, 2, 12, ya).await;
    quitar(&app, &dueno, 1).await.json(200);
    // Hace dos días y medio que la quitaron.
    let hace = 60 * HORA;
    hace_ese_tiempo(&prueba, MARIA, hace).await;
    let horas: Vec<i64> = [70, 69, 65, 61, 59, 30, 2, 0]
        .iter()
        .map(|h| ya - h * HORA)
        .collect();
    for vuelta in 0..2 {
        for (v, hora) in (1..).zip(&horas) {
            let r = vender(&app, &maria, v, una_leche(*hora)).await;
            // Sin productos: la forma de lo que entrega una sesión cerrada.
            entregada(&r, if vuelta == 0 { 201 } else { 200 }, v, 450);
        }
    }
    for v in 1..=8 {
        let esperado = (MARIA.to_owned(), "tras_un_cierre".to_owned());
        assert_eq!(quien_y_marcas(&prueba, v).await, esperado, "{v}");
    }
    let quedan = "SELECT stock::text FROM productos";
    assert_eq!(prueba.filas(quedan).await, ["16"]);
    let marcadas = ver_marcadas(&app, &dueno, None).await.json(200);
    assert_eq!(marcadas["ventas"].as_array().unwrap().len(), 8);

    // Más de 3 días después ya no. Lo de antes sigue entrando.
    hace_ese_tiempo(&prueba, MARIA, 13 * HORA).await;
    let r = vender(&app, &maria, 9, una_leche(ya)).await;
    assert_eq!(r.par(), FUERA_DE_PLAZO);
    let r = vender(&app, &maria, 10, una_leche(ya - 75 * HORA)).await;
    entregada(&r, 201, 10, 450);
    // Vender es lo único: ni ver, ni anular lo suyo.
    assert_eq!(ventas_del_dia(&app, &maria, "").await.par(), RETIRADO);
    assert_eq!(anular(&app, &maria, 1).await.par(), RETIRADO);
}

/// Una sesión suya que ya estaba cerrada también entrega, y marcado: a su celular le quitaron el acceso.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_lo_de_una_sesion_de_antes_va_marcado(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, ya) = bodega(&prueba).await;
    let salio = entro(&prueba, MARIA, 2, 12, ya).await;
    prueba.cerrada(12, "salir", ya - DIA).await;
    let r = vender(&app, &salio, 1, una_leche(ya - 2 * DIA)).await;
    entregada(&r, 201, 1, 450);
    assert_eq!(
        quien_y_marcas(&prueba, 1).await.1,
        "",
        "hasta ahí, sin marca"
    );
    quitar(&app, &dueno, 1).await.json(200);
    let r = vender(&app, &salio, 2, una_leche(ya - 2 * DIA)).await;
    entregada(&r, 201, 2, 450);
    let esperado = (MARIA.to_owned(), "tras_un_cierre".to_owned());
    assert_eq!(quien_y_marcas(&prueba, 2).await, esperado);
}

/// Una venta que hizo María la entrega quien entró después en ese celular: queda a nombre de ella, y la base sabe
/// quién la envió. No sale por ninguna ruta.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_quien_la_entrego(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, ya) = bodega(&prueba).await;
    entro(&prueba, MARIA, 2, 12, ya).await;
    prueba.cerrada(12, "salir", ya - 2 * DIA).await;
    let rosa = Abierta {
        n: 22,
        celular: ROSA,
        aparato: 2,
        modelo: None,
        entro: ya - DIA,
        usado: ya - HORA,
    };
    let rosa = prueba.abrir(&rosa).await;
    let de_maria = vender(&app, &rosa, 1, una_leche(ya - 3 * DIA)).await;
    let de_rosa = vender(&app, &rosa, 2, una_leche(ya - HORA)).await;
    let entrego = "SELECT concat_ws('|', u.celular, coalesce(e.celular, '-')) FROM ventas v
                     JOIN usuarios u ON u.bodega_id = v.bodega_id AND u.id = v.usuario_id
                     LEFT JOIN usuarios e ON e.bodega_id = v.bodega_id AND e.id = v.entrego_id
                    ORDER BY v.id";
    assert_eq!(
        prueba.filas(entrego).await,
        ["900000002|900000011", "900000011|-"]
    );
    let mut dicho = vec![de_maria.texto, de_rosa.texto];
    for v in [1, 2] {
        dicho.push(ver_venta(&app, &dueno, v).await.texto);
    }
    dicho.push(ventas_del_dia(&app, &dueno, "").await.texto);
    for texto in dicho {
        assert!(!texto.contains("entrego"), "{texto}");
        assert!(!texto.contains(&vendedor_id(2)), "{texto}");
    }
}

/// Lo que María hizo antes de que la quitaran, si lo envía Rosa con su sesión abierta en ese celular, entra sin
/// marca: manda la sesión que envía. Con el token de María, lo mismo va marcado.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_06_lo_de_ella_que_envia_otra_va_sin_marca(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, ya) = bodega(&prueba).await;
    // La quitaron hace dos días, y Rosa entró en ese celular hace uno.
    let maria = entro(&prueba, MARIA, 2, 12, ya).await;
    quitar(&app, &dueno, 1).await.json(200);
    hace_ese_tiempo(&prueba, MARIA, 2 * DIA).await;
    let rosa = Abierta {
        n: 22,
        celular: ROSA,
        aparato: 2,
        modelo: None,
        entro: ya - DIA,
        usado: ya - HORA,
    };
    let rosa = prueba.abrir(&rosa).await;
    for (v, token, marcas) in [(1, &rosa, ""), (2, &maria, "tras_un_cierre")] {
        let r = vender(&app, token, v, una_leche(ya - 3 * DIA)).await;
        r.json(201);
        let esperado = (MARIA.to_owned(), marcas.to_owned());
        assert_eq!(quien_y_marcas(&prueba, v).await, esperado, "{v}");
    }
}

// --- CA-7 ---

/// Al devolverle el acceso no revive ninguna sesión, y lo que llega con un token de antes entra marcado. Lo de la
/// sesión nueva, no.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_07_al_volver_no_revive_ninguna_sesion(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, ya) = bodega(&prueba).await;
    let abierta = entro(&prueba, MARIA, 2, 12, ya).await;
    let salio = entro(&prueba, MARIA, 3, 13, ya).await;
    prueba.cerrada(13, "salir", ya - DIA).await;
    // Sin usarse hace más de 90 días: ya no servía, y nadie la había cerrado.
    let olvidada = entro(&prueba, MARIA, 4, 14, ya).await;
    prueba
        .sql(&format!(
            "UPDATE sesiones SET creada_en = now() - interval '92 days', usada_en = now() - interval '91 days'
              WHERE id = '{}'",
            sesion_id(14)
        ))
        .await;
    quitar(&app, &dueno, 1).await.json(200);
    let como_quedaron = prueba.sesiones_de(MARIA).await;
    assert_eq!(como_quedaron, ["2|retirado|t", "3|salir|t", "4|retirado|t"]);

    let (codigo, _) = con_su_codigo(&dar_codigo(&app, &dueno, 1).await);
    assert_eq!(prueba.sesiones_de(MARIA).await, como_quedaron);
    prueba.sql("UPDATE sesiones SET usada_en = now()").await;
    for (caso, token, mensaje) in [
        ("abierta", &abierta, RETIRADO),
        ("de la que salió", &salio, SESION_CERRADA),
        ("olvidada", &olvidada, RETIRADO),
    ] {
        assert_eq!(listar(&app, token).await.par(), mensaje, "{caso}");
        assert_eq!(
            cambiar_pin(&app, token, PIN, PIN_NUEVO).await.par(),
            mensaje
        );
    }
    for (v, token) in [(1, &abierta), (2, &salio)] {
        let r = vender(&app, token, v, una_leche(ya - 2 * DIA)).await;
        entregada(&r, 201, v, 450);
        let esperado = (MARIA.to_owned(), "tras_un_cierre".to_owned());
        assert_eq!(quien_y_marcas(&prueba, v).await, esperado, "{v}");
    }

    // Entra con su PIN de antes: es una sesión nueva, y lo que vende va sin marca.
    let nueva = entrar_con(&app, (MARIA, PIN), 2, json!({}))
        .await
        .token(201);
    let r = vender(&app, &nueva, 3, una_leche(reloj())).await;
    assert_eq!(r.json(201)["total"], 450);
    assert_eq!(quien_y_marcas(&prueba, 3).await.1, "");
    // Los de antes siguen sin servir, y al crear otro PIN tampoco entregan.
    assert_eq!(listar(&app, &abierta).await.par(), RETIRADO);
    usar(&app, con_codigo(MARIA, &codigo, PIN_NUEVO, 2))
        .await
        .token(201);
    let r = vender(&app, &abierta, 4, una_leche(ya - 2 * DIA)).await;
    assert_eq!(r.par(), RETIRADO);
}

// --- CA-9 ---

/// La bodega con María, que tiene un código, y Rosa, a la que ya habían quitado; y el administrador.
struct DePlan {
    prueba: Prueba,
    app: Router,
    dueno: String,
    maria: String,
    rosa: String,
    admin: String,
    ya: i64,
}

async fn por_cambiar_de_plan(prueba: Prueba) -> DePlan {
    let (app, _, ya) = bodega(&prueba).await;
    let admin = prueba.con_administrador().await;
    prueba.sql("DELETE FROM sesiones").await;
    let dueno = entro(&prueba, DUENO, 1, 11, ya).await;
    let maria = entro(&prueba, MARIA, 2, 12, ya).await;
    let rosa = entro(&prueba, ROSA, 3, 13, ya).await;
    quitar(&app, &dueno, 2).await.json(200);
    dar_codigo(&app, &dueno, 1).await.json(201);
    // María fue la última en usar la app: el que queda abierto es igual el del dueño.
    prueba
        .sql(&format!(
            "UPDATE sesiones SET usada_en = now() - interval '9 minutes' WHERE id = '{}'",
            sesion_id(11)
        ))
        .await;
    prueba.ultimo_uso(12).await;
    DePlan {
        prueba,
        app,
        dueno,
        maria,
        rosa,
        admin,
        ya,
    }
}

impl Prueba {
    async fn ultimo_uso(&self, n: u32) {
        self.sql(&format!(
            "UPDATE sesiones SET usada_en = now() WHERE id = '{}'",
            sesion_id(n)
        ))
        .await;
    }
}

/// Cómo queda todo al bajar a Básico: María sin acceso por el plan, sin código y con sus celulares cerrados; Rosa,
/// como estaba; y el dueño, adentro.
async fn quedo_en_basico(p: &DePlan) {
    let (prueba, app) = (&p.prueba, &p.app);
    assert_eq!(prueba.acceso_de(1).await, "f|t|t|f");
    assert_eq!(prueba.acceso_de(2).await, "f|f|t|f", "Rosa");
    assert_eq!(prueba.sesiones_de(MARIA).await, ["2|cambio_de_plan|f"]);
    assert_eq!(prueba.sesiones_de(DUENO).await, ["1|-|f"]);
    let r = listar(app, &p.maria).await;
    assert_eq!(r.par(), SIN_VENDEDORES_POR_EL_PLAN);
    assert_eq!(listar(app, &p.rosa).await.par(), RETIRADO);
    let r = entrar_con(app, (MARIA, PIN), 2, json!({})).await;
    assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
    let lista = ver_vendedores(app, &p.dueno).await;
    assert_eq!(lista.json(200)["tope"], 0);
    let mut estan = como_estan(&lista);
    estan.sort();
    assert_eq!(estan, ["María|sin_acceso_por_plan", "Rosa|sin_acceso"]);
}

/// Negocio a Básico desde el panel. Lo que María ya había vendido entra sin marca; lo que hizo hasta 3 días
/// después, marcado; lo demás no entra. Lo de Rosa sigue marcado.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_de_negocio_a_basico(_: PgPoolOptions, conexion: PgConnectOptions) {
    let p = por_cambiar_de_plan(Prueba::nueva(conexion)).await;
    let (prueba, app, ya) = (&p.prueba, &p.app, p.ya);
    activar_un_mes(app, &p.admin, (1, 1), "basico")
        .await
        .json(200);
    quedo_en_basico(&p).await;
    // Hace un día que bajó.
    hace_ese_tiempo(prueba, MARIA, DIA).await;
    for (v, token, hace, quien, marcas) in [
        (1, &p.maria, 5 * DIA, MARIA, ""),
        (2, &p.maria, DIA + HORA, MARIA, ""),
        (3, &p.maria, 23 * HORA, MARIA, "tras_un_cierre"),
        (4, &p.maria, 0, MARIA, "tras_un_cierre"),
        (5, &p.rosa, 5 * DIA, ROSA, "tras_un_cierre"),
    ] {
        let r = vender(app, token, v, una_leche(ya - hace)).await;
        entregada(&r, 201, v, 450);
        let esperado = (quien.to_owned(), marcas.to_owned());
        assert_eq!(quien_y_marcas(prueba, v).await, esperado, "{v}");
    }
    hace_ese_tiempo(prueba, MARIA, 2 * DIA + HORA).await;
    let r = vender(app, &p.maria, 6, una_leche(ya)).await;
    assert_eq!(r.par(), FUERA_DE_PLAZO);
    let r = vender(app, &p.maria, 7, una_leche(ya - 5 * DIA)).await;
    entregada(&r, 201, 7, 450);
    assert_eq!(quien_y_marcas(prueba, 7).await.1, "");

    // En Básico el dueño la quita: desde ahí, marcado, también lo de antes.
    let quitada = quitar(app, &p.dueno, 1).await.json(200);
    assert_eq!(quitada["estado"], "sin_acceso");
    assert_eq!(prueba.acceso_de(1).await, "f|f|t|f");
    let r = vender(app, &p.maria, 8, una_leche(ya - 5 * DIA)).await;
    entregada(&r, 201, 8, 450);
    assert_eq!(quien_y_marcas(prueba, 8).await.1, "tras_un_cierre");
}

/// Volver a Negocio, activando o deshaciendo, no devuelve ningún acceso. El dueño les da un código, y entran con su
/// PIN de antes. Deshacer hacia Básico hace lo mismo que activarlo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_de_ida_y_de_vuelta(_: PgPoolOptions, conexion: PgConnectOptions) {
    let p = por_cambiar_de_plan(Prueba::nueva(conexion)).await;
    let (prueba, app) = (&p.prueba, &p.app);
    activar_un_mes(app, &p.admin, (1, 1), "basico")
        .await
        .json(200);
    quedo_en_basico(&p).await;

    // Deshacer vuelve a Negocio: siguen afuera.
    let sigue_afuera = async || {
        assert_eq!(prueba.acceso_de(1).await, "f|t|t|f");
        assert_eq!(prueba.sesiones_de(MARIA).await[0], "2|cambio_de_plan|f");
        let r = listar(app, &p.maria).await;
        assert_eq!(r.par(), SIN_VENDEDORES_POR_EL_PLAN);
        let r = entrar_con(app, (MARIA, PIN), 2, json!({})).await;
        assert_eq!(r.par(), CREDENCIALES_INVALIDAS);
        let lista = ver_vendedores(app, &p.dueno).await.json(200);
        assert_eq!(lista["tope"], 10);
    };
    deshacer(app, &p.admin, (1, 1)).await.json(200);
    sigue_afuera().await;
    // Y activando Básico y después Negocio, también.
    activar_un_mes(app, &p.admin, (1, 2), "basico")
        .await
        .json(200);
    activar_un_mes(app, &p.admin, (1, 3), "negocio")
        .await
        .json(200);
    sigue_afuera().await;

    // «El dueño les da un código»: con acceso, y vale su PIN de antes.
    dar_codigo(app, &p.dueno, 1).await.json(201);
    assert_eq!(prueba.acceso_de(1).await, "t|f|t|t");
    let otra = entrar_con(app, (MARIA, PIN), 2, json!({})).await.token(201);
    listar(app, &otra).await.json(200);
    let r = listar(app, &p.maria).await;
    assert_eq!(r.par(), SIN_VENDEDORES_POR_EL_PLAN, "la de antes no revive");

    // Deshacer la de Negocio vuelve a Básico: otra vez afuera, y el dueño adentro.
    deshacer(app, &p.admin, (1, 3)).await.json(200);
    assert_eq!(
        prueba.suscripcion(1).await.split('|').next(),
        Some("basico")
    );
    assert_eq!(prueba.acceso_de(1).await, "f|t|t|f");
    let r = listar(app, &otra).await;
    assert_eq!(r.par(), SIN_VENDEDORES_POR_EL_PLAN);
    listar(app, &p.dueno).await.json(200);
    assert_eq!(prueba.sin_cerrar().await, [1]);
}

/// Si en Básico hubiera un vendedor con acceso, al ingresar o al usar un código recibe el 401 de siempre y no cierra
/// el celular del dueño.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_en_basico_un_vendedor_no_entra(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, _) = bodega(&prueba).await;
    prueba.codigo_puesto(MARIA, CODIGO).await;
    prueba.sql("UPDATE bodegas SET plan = 'basico'").await;
    let antes = prueba.foto_sin_intentos().await;
    for a in [1, 2] {
        let r = entrar_con(&app, (MARIA, PIN), a, json!({})).await;
        assert_eq!(r.par(), CREDENCIALES_INVALIDAS, "celular {a}");
        let r = usar(&app, con_codigo(MARIA, CODIGO, PIN_NUEVO, a)).await;
        assert_eq!(r.par(), CODIGO_DE_PIN_ERRADO, "celular {a}");
    }
    assert_eq!(prueba.foto_sin_intentos().await, antes);
    listar(&app, &dueno).await.json(200);
}

/// «Bajar de plan mientras entra»: con el PIN o con su código, y en cualquier orden, no queda adentro ningún
/// vendedor, y el dueño sigue.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_bajar_de_plan_mientras_entra(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let servidores = [prueba.servidor(CLAVE), prueba.servidor(CLAVE)];
    let admin = prueba.con_administrador().await;
    let candados = fuera(&prueba).await;
    // 24: seis de cada una de las cuatro formas.
    for n in 10..34 {
        prueba.olvidar_intentos().await;
        let dueno = prueba.bodega_al_dia(n).await;
        let celular = format!("9001{n:05}");
        prueba.con_vendedor(n, n, ("María", &celular)).await;
        prueba.codigo_puesto(&celular, CODIGO).await;
        let vista = ver_bodega(&servidores[0], &admin, n).await.json(200);
        let ultimo = vista["si_activas"][0].as_str().unwrap();
        let baja = (
            servidores[1].clone(),
            Some(admin.clone()),
            Encargo::json(
                "PUT",
                ruta_activacion(n, 1),
                datos_de_activacion("basico", 1, 3_000, ultimo),
            ),
        );
        let (con_el_pin, baja_antes) = (n % 2 == 0, n % 4 < 2);
        let entra = if con_el_pin {
            let cuerpo = json!({ "celular": celular, "pin": PIN, "dispositivo": aparato(2) });
            Encargo::json("POST", "/v1/sesiones".to_owned(), cuerpo)
        } else {
            let cuerpo = con_codigo(&celular, CODIGO, PIN_NUEVO, 2);
            Encargo::json("POST", OLVIDADO.to_owned(), cuerpo)
        };
        let entra = (servidores[0].clone(), None, entra);
        let en_orden = if baja_antes {
            [baja, entra]
        } else {
            [entra, baja]
        };
        let caso = format!("ronda {n}, con el PIN: {con_el_pin}, baja antes: {baja_antes}");
        let (mut r, cruzados) = uno_tras_otro(&prueba, &candados, &[n], en_orden).await;
        assert!(cruzados, "{caso}");
        if baja_antes {
            r.reverse();
        }
        r[1].json(200);
        if baja_antes {
            let rechazo = if con_el_pin {
                CREDENCIALES_INVALIDAS
            } else {
                CODIGO_DE_PIN_ERRADO
            };
            assert_eq!(r[0].par(), rechazo, "{caso}");
        } else {
            let r = listar(&servidores[0], &r[0].token(201)).await;
            assert_eq!(r.par(), SIN_VENDEDORES_POR_EL_PLAN, "{caso}");
        }
        assert_eq!(prueba.acceso_de(n).await, "f|t|t|f", "{caso}");
        assert_eq!(listar(&servidores[0], &dueno).await.estado, 200, "{caso}");
    }
}

/// Vence la gracia: siguen con acceso y con su sesión, y solo miran.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_09_en_solo_ver_siguen_y_solo_miran(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, ya) = bodega(&prueba).await;
    let maria = entro(&prueba, MARIA, 2, 12, ya).await;
    prueba.vencer_hace(&bodega_id(1), DIA).await;
    assert_eq!(listar(&app, &maria).await.json(200)["solo_ver"], true);
    let r = crear_cliente(&app, &maria, 2, datos_de_cliente("Alguien", None)).await;
    assert_eq!(r.par(), SOLO_VER);
    entrar_con(&app, (MARIA, PIN), 3, json!({}))
        .await
        .token(201);
    let lista = ver_vendedores(&app, &dueno).await;
    assert_eq!(como_estan(&lista), ["María|con_acceso", "Rosa|con_acceso"]);
    assert_eq!(lista.json(200)["tope"], 10);
}

// --- CA-12 y CA-5 ---

/// Con `todas=si`, «Salir» cierra todas las sesiones de ese celular en esa bodega, de cualquier persona, con una
/// sola salida anotada: la de quien salió. Los otros celulares siguen, y ese mismo en otra bodega, también.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_salir_cierra_todas_las_de_ese_celular(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, _) = bodega(&prueba).await;
    // Son cinco celulares: el del dueño, el 2 y tres de Rosa. En el 2 hay cuatro sesiones, de tres personas.
    let maria = prueba.abierta_en(MARIA, 2, 12).await;
    let otra_suya = prueba.abierta_en(MARIA, 2, 13).await;
    let de_rosa = prueba.abierta_en(ROSA, 2, 14).await;
    let del_dueno = prueba.abierta_en(DUENO, 2, 15).await;
    for n in 3..=5 {
        prueba.abierta_en(ROSA, n, 20 + n).await;
    }
    // El dueño de la vecina usó una vez ese mismo celular.
    prueba.bodega_al_dia(3).await;
    let vecina = prueba.abierta_en(&celular_de(3), 2, 30).await;
    // Y una que ya venció, sin que nadie la cerrara.
    prueba.abierta_en(ROSA, 2, 16).await;
    prueba
        .sql(&format!(
            "UPDATE sesiones SET usada_en = now() - interval '91 days' WHERE huella = sha256('{:064x}')",
            16
        ))
        .await;
    let r = entrar_con(&app, (MARIA, PIN), 6, json!({})).await;
    assert_eq!(tope(&r), json!([]), "no hay lugar");

    let r = salir_del_celular(&app, &maria).await;
    assert_eq!(r.par(), (204, ""));
    for token in [&maria, &otra_suya, &de_rosa, &del_dueno] {
        assert_eq!(listar(&app, token).await.par(), SESION_CERRADA);
    }
    let en_el_2 = format!(
        "SELECT DISTINCT concat_ws('|', motivo_cierre, apartada_en IS NULL, conocido) FROM sesiones
          WHERE dispositivo = '{}' AND bodega_id = '{}'",
        aparato(2),
        bodega_id(1)
    );
    assert_eq!(prueba.filas(&en_el_2).await, ["salir|t|t"]);
    assert_eq!(prueba.anotaron("salida").await, ["900000002|2"]);
    for token in [&dueno, &vecina] {
        assert_eq!(listar(&app, token).await.estado, 200);
    }
    // Su lugar queda libre en el acto.
    entrar_con(&app, (MARIA, PIN), 6, json!({}))
        .await
        .token(201);
    // Repetirlo con un token cerrado es como hoy.
    let antes = prueba.foto(None).await;
    let r = salir_del_celular(&app, &maria).await;
    assert_eq!(r.par(), SESION_CERRADA);
    assert_eq!(prueba.foto(None).await, antes);
}

/// Descartar un ingreso que llegó tarde cierra solo la suya. Otro valor de `todas` no se entiende, y va antes que
/// la sesión.
///
/// Pasa hoy: es lo que «Salir» hacía siempre, y tiene que seguir así cuando B1 cierre todas con `todas=si`.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_12_sin_el_dato_cierra_solo_la_suya(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, _, _) = bodega(&prueba).await;
    let primera = prueba.abierta_en(MARIA, 2, 12).await;
    let tardia = prueba.abierta_en(MARIA, 2, 13).await;
    let de_rosa = prueba.abierta_en(ROSA, 2, 14).await;
    let antes = prueba.foto(None).await;
    for todas in ["no", "", "SI", "true"] {
        let ruta = format!("/v1/sesiones/actual?todas={todas}");
        for token in [Some(&*tardia), None] {
            let r = pedir(&app, "DELETE", &ruta, token, None).await;
            assert_eq!(r.par(), PEDIDO_INVALIDO, "{todas:?}");
        }
    }
    assert_eq!(prueba.foto(None).await, antes);
    assert_eq!(salir(&app, &tardia).await.par(), (204, ""));
    assert_eq!(listar(&app, &tardia).await.par(), SESION_CERRADA);
    for token in [&primera, &de_rosa] {
        assert_eq!(listar(&app, token).await.estado, 200);
    }
    assert_eq!(prueba.anotaron("salida").await, ["900000002|2"]);
}

/// El dueño usa su celular y entra María sin que él salga: la app cierra la de él con su token, sin `todas`. La de
/// ella sigue, y la lista de celulares dice su nombre donde antes no decía ninguno.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_05_maria_entra_sin_que_el_dueno_salga(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, _) = bodega(&prueba).await;
    let otro = prueba.abierta(DUENO, 7).await;
    let personas = async || -> Vec<Value> {
        let lista = ver_celulares(&app, &otro).await.json(200);
        let celulares = lista["celulares"].as_array().unwrap().iter();
        celulares.map(|c| c["persona"].clone()).collect()
    };
    assert_eq!(personas().await, [Value::Null, Value::Null]);
    let maria = entrar_con(&app, (MARIA, PIN), 1, json!({}))
        .await
        .token(201);
    assert_eq!(salir(&app, &dueno).await.par(), (204, ""));
    assert_eq!(listar(&app, &dueno).await.par(), SESION_CERRADA);
    listar(&app, &maria).await.json(200);
    assert_eq!(personas().await, [Value::Null, json!("María")]);
    // Es un solo celular. Si el dueño vuelve a entrar en él, ya no es de ella.
    entrar_con(&app, (DUENO, PIN), 1, json!({}))
        .await
        .token(201);
    assert_eq!(personas().await, [Value::Null, Value::Null]);
}
