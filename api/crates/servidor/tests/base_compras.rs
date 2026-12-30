//! Spec 023, CA-19 a CA-23, por la ruta: completar lo pagado de una llegada, anular una compra y la lista. Los
//! textos, el orden de los errores y las cifras son los de `contrato/valores.md`, escritos a mano. Todas las
//! filas de «Completar» y de «Anular», las 200 bodegas al azar y las cien rondas están en
//! `datos/tests/base_compras*.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use axum::Router;
use comun::compras::*;
use comun::panel::{bodega_id, celular_de};
use comun::solo_ver::SOLO_VER;
use comun::vendedores::MARIA;
use comun::*;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

const LECHE: u32 = 1;
const PAN: u32 = 2;
const DISTRIBUIDORA: &str = "Distribuidora de ejemplo";

/// La bodega 1, con su dueño y con María, una leche y un pan sin contar.
struct Tienda {
    app: Router,
    dueno: String,
    maria: String,
}

impl Tienda {
    async fn nueva(prueba: &Prueba) -> Self {
        let dueno = prueba.bodega_al_dia(1).await;
        prueba.con_vendedor(1, 1, ("María", MARIA)).await;
        let maria = prueba.abierta_en(MARIA, 50, 50).await;
        for (n, codigo, nombre, precio) in [
            (LECHE, "7751271021975", "Leche Gloria 400 g", 450),
            (PAN, "2413860000017", "Pan francés", 30),
        ] {
            prueba
                .producto(&bodega_id(1), &id(n), codigo, nombre, "unidad", precio)
                .await;
        }
        Self {
            app: prueba.servidor(CLAVE),
            dueno,
            maria,
        }
    }

    /// La anota María, sin lo pagado.
    async fn anota(&self, l: u32, producto: u32, cantidad: i64) -> Value {
        let pedido = llegada(producto, cantidad);
        recibir(&self.app, &self.maria, l, pedido).await.json(201)
    }

    /// La anota el dueño, con lo pagado.
    async fn compra(&self, l: u32, producto: u32, cantidad: i64, pagado: i64) {
        let pedido = compra(llegada(producto, cantidad), Some(pagado), None);
        comprar(&self.app, &self.dueno, l, pedido).await.json(201);
    }

    async fn completa(&self, l: u32, pagado: i64, proveedor: Option<&str>) -> Respuesta {
        completar(&self.app, &self.dueno, l, pagado, proveedor).await
    }

    async fn anula(&self, l: u32) -> Respuesta {
        anular_compra(&self.app, &self.dueno, l).await
    }

    /// Lo que cuesta ese producto, según la ruta del dueño: lo pagado y por cuántos.
    async fn cuesta(&self, n: u32) -> Value {
        let visto = ver_con_costo(&self.app, &self.dueno, n).await.json(200);
        visto["costo"].clone()
    }

    async fn stock(&self, n: u32) -> i64 {
        let lista = listar(&self.app, &self.maria).await.json(200);
        let productos = lista["productos"].as_array().unwrap();
        let el = productos.iter().find(|p| p["id"] == id(n)).unwrap();
        el["stock"].as_i64().unwrap()
    }
}

fn costo(pagado: i64, cantidad: i64) -> Value {
    json!({ "pagado": pagado, "cantidad": cantidad })
}

/// El día en que se anotó esa llegada, en Lima, según la base.
async fn dia_de(prueba: &Prueba, l: u32) -> String {
    let dia = format!(
        "SELECT (en AT TIME ZONE 'America/Lima')::date::text FROM movimientos_stock WHERE id = '{}'",
        llegada_id(l)
    );
    prueba.filas(&dia).await.remove(0)
}

// --- CA-19 ---

/// Completar responde la compra entera, con quién la anotó: 201 la primera vez y 200 después. El costo de hoy es
/// el de la última que llegó.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_19_completar_repetir_y_cambiar_de_idea(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let t = Tienda::nueva(&prueba).await;
    t.compra(1, LECHE, 10, 3_800).await;
    t.anota(2, LECHE, 10).await;
    assert_eq!(t.cuesta(LECHE).await, costo(3_800, 10));
    let completa = json!({
        "id": llegada_id(2), "producto_id": id(LECHE), "nombre": "Leche Gloria 400 g",
        "se_vende_por": "unidad", "cantidad": 10, "pagado": 4_200, "proveedor": DISTRIBUIDORA,
        "dia": dia_de(&prueba, 2).await, "anoto": "María",
    });
    let r = t.completa(2, 4_200, Some(DISTRIBUIDORA)).await;
    assert_eq!(r.json(201), completa);
    assert_eq!(t.cuesta(LECHE).await, costo(4_200, 10));
    let (libro, antes) = (prueba.libro().await, prueba.sin_sesiones().await);
    assert_eq!(libro.len(), 2, "completar no mueve el stock");
    let r = t.completa(2, 4_200, Some(DISTRIBUIDORA)).await;
    assert_eq!(r.json(200), completa);
    // No decir el proveedor es decir que no tiene: vacío o sin él, y la guardada tiene uno.
    let vacio = json!({ "pagado": 4_200, "proveedor": null });
    let r = poner(&t.app, &t.dueno, &ruta_pagado(2), vacio.clone()).await;
    assert_eq!(r.par(), COMPRA_YA_COMPLETADA);
    for (pagado, proveedor) in [
        (4_300, Some(DISTRIBUIDORA)),
        (4_300, None),
        (4_200, Some("Otra")),
        (4_200, None),
    ] {
        let r = t.completa(2, pagado, proveedor).await;
        assert_eq!(r.par(), COMPRA_YA_COMPLETADA, "{pagado} {proveedor:?}");
    }
    assert_eq!(prueba.sin_sesiones().await, antes);
    assert_eq!(
        prueba.anotado_de_compras().await,
        [format!("compra_completada|{}|02|-|-", celular_de(1))]
    );

    // Una del dueño que decía a quién y no cuánto: al completarla sin decirlo, queda sin proveedor.
    let a_quien = compra(llegada(PAN, 20), None, Some(DISTRIBUIDORA));
    comprar(&t.app, &t.dueno, 5, a_quien).await.json(201);
    let sin_el = t.completa(5, 700, None).await.json(201);
    assert_eq!(sin_el["proveedor"], json!(null));
    assert_eq!(t.completa(5, 700, None).await.json(200), sin_el);
    let r = poner(&t.app, &t.dueno, &ruta_pagado(5), con(vacio, "pagado", 700)).await;
    assert_eq!(r.json(200), sin_el);
    let r = t.completa(5, 700, Some(DISTRIBUIDORA)).await;
    assert_eq!(r.par(), COMPRA_YA_COMPLETADA);
    assert!(prueba.compras().await.contains(&"05|-|700".to_owned()));

    // La de antes, completada tarde, no cambia lo que cuesta hoy.
    t.anota(3, PAN, 50).await;
    t.compra(4, PAN, 50, 1_100).await;
    t.completa(3, 1_000, None).await.json(201);
    assert_eq!(t.cuesta(PAN).await, costo(1_100, 50));
}

/// El orden de «Errores nuevos»: 400, 401, 403, 422, 404 y 409. El mismo pedido malo, con más de una falla, da
/// la primera; y ninguno guarda nada.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_19_ca_20_los_errores_en_su_orden(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let t = Tienda::nueva(&prueba).await;
    t.anota(1, LECHE, 10).await;
    t.anota(2, LECHE, 10).await;
    t.compra(3, LECHE, 10, 3_800).await;
    t.anula(2).await.json(201);
    let correccion_1 = correccion(LECHE, 20, 21, Some("conteo"));
    corregir(&t.app, &t.maria, 1, correccion_1).await.json(201);
    let antes = prueba.sin_sesiones().await;
    let nadie = "0".repeat(64);
    let largo = "a".repeat(61);
    let pagado = |id: &str| format!("{COMPRAS}/{id}/pagado");
    let anulacion = |id: &str| format!("{COMPRAS}/{id}/anulacion");
    let no_esta = llegada_id(99);
    let casos = [
        // Lo que no se entiende, antes que quién pide.
        (&nadie, pagado("1"), lo_pagado(4_200, None), PEDIDO_INVALIDO),
        (&nadie, pagado(&no_esta), json!({}), PEDIDO_INVALIDO),
        (
            &t.maria,
            pagado(&no_esta),
            json!({ "pagado": "42" }),
            PEDIDO_INVALIDO,
        ),
        (
            &t.dueno,
            pagado(&no_esta),
            json!({ "pagado": null }),
            PEDIDO_INVALIDO,
        ),
        (
            &t.dueno,
            pagado(&no_esta),
            json!({ "pagado": 42.5 }),
            PEDIDO_INVALIDO,
        ),
        (
            &t.dueno,
            pagado(&no_esta),
            con(lo_pagado(4_200, None), "cantidad", 5),
            PEDIDO_INVALIDO,
        ),
        (&nadie, anulacion("1"), json!({}), PEDIDO_INVALIDO),
        (
            &t.maria,
            anulacion(&no_esta),
            json!({ "hora": 1 }),
            PEDIDO_INVALIDO,
        ),
        // Quién pide, antes que lo que dice.
        (&nadie, pagado(&no_esta), lo_pagado(0, None), SESION_CERRADA),
        (&nadie, anulacion(&no_esta), json!({}), SESION_CERRADA),
        (
            &t.maria,
            pagado(&llegada_id(1)),
            lo_pagado(0, None),
            SOLO_DUENO,
        ),
        (&t.maria, anulacion(&llegada_id(1)), json!({}), SOLO_DUENO),
        // Lo que dice, antes que si existe.
        (
            &t.dueno,
            pagado(&no_esta),
            lo_pagado(0, Some("")),
            COSTO_INVALIDO,
        ),
        (
            &t.dueno,
            pagado(&no_esta),
            lo_pagado(-1, None),
            COSTO_INVALIDO,
        ),
        (
            &t.dueno,
            pagado(&llegada_id(1)),
            lo_pagado(10_000_000, None),
            COSTO_INVALIDO,
        ),
        (
            &t.dueno,
            pagado(&no_esta),
            lo_pagado(1, Some(" ")),
            PROVEEDOR_INVALIDO,
        ),
        (
            &t.dueno,
            pagado(&llegada_id(1)),
            lo_pagado(1, Some(&largo)),
            PROVEEDOR_INVALIDO,
        ),
        // Lo que no es una llegada tampoco es una compra.
        (
            &t.dueno,
            pagado(&no_esta),
            lo_pagado(1, None),
            COMPRA_NO_EXISTE,
        ),
        (
            &t.dueno,
            pagado(&correccion_id(1)),
            lo_pagado(1, None),
            COMPRA_NO_EXISTE,
        ),
        (&t.dueno, anulacion(&no_esta), json!({}), COMPRA_NO_EXISTE),
        (
            &t.dueno,
            anulacion(&correccion_id(1)),
            json!({}),
            COMPRA_NO_EXISTE,
        ),
        (
            &t.dueno,
            pagado(&llegada_id(2)),
            lo_pagado(1, None),
            COMPRA_ANULADA,
        ),
        (
            &t.dueno,
            pagado(&llegada_id(3)),
            lo_pagado(1, None),
            COMPRA_YA_COMPLETADA,
        ),
    ];
    for (token, ruta, cuerpo, esperado) in casos {
        let r = poner(&t.app, token, &ruta, cuerpo.clone()).await;
        assert_eq!(r.par(), esperado, "{ruta} {cuerpo}");
        assert_eq!(prueba.sin_sesiones().await, antes, "{ruta} {cuerpo}");
    }
    // Los topes, que sí valen: S/ 0.01, S/ 99999.99 y 60 letras.
    t.anota(4, PAN, 1).await;
    t.completa(4, 9_999_999, Some(&"ñ".repeat(60)))
        .await
        .json(201);
    t.completa(1, 1, Some("a")).await.json(201);
}

/// En «Solo ver» el 404 y el 409 se dicen antes, y lo repetido se contesta. Que no entra nada está en
/// `base_solo_ver.rs`.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_19_ca_20_solo_ver_va_al_final(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let t = Tienda::nueva(&prueba).await;
    for l in [1, 2, 3] {
        t.anota(l, LECHE, 10).await;
    }
    t.completa(1, 4_200, None).await.json(201);
    t.anula(2).await.json(201);
    prueba.vencer_hace(&bodega_id(1), DIA).await;
    let antes = prueba.sin_sesiones().await;
    assert_eq!(t.completa(9, 4_200, None).await.par(), COMPRA_NO_EXISTE);
    assert_eq!(t.anula(9).await.par(), COMPRA_NO_EXISTE);
    assert_eq!(t.completa(2, 4_200, None).await.par(), COMPRA_ANULADA);
    assert_eq!(t.completa(1, 4_300, None).await.par(), COMPRA_YA_COMPLETADA);
    t.completa(1, 4_200, None).await.json(200);
    t.anula(2).await.json(200);
    assert_eq!(t.completa(3, 4_200, None).await.par(), SOLO_VER);
    assert_eq!(t.anula(3).await.par(), SOLO_VER);
    assert_eq!(prueba.sin_sesiones().await, antes);
}

// --- CA-20 ---

/// CO-08 entero: hay 0, María vende 2 y quedan −2, llegan 10 y quedan 8. El dueño anula esa llegada y vuelve a
/// −2, con el costo de antes. Otra vez, 200 y nada cambia.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn co_08_ca_20_anular_por_la_ruta(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let t = Tienda::nueva(&prueba).await;
    let cero = correccion(LECHE, 0, 0, None);
    corregir(&t.app, &t.maria, 1, cero).await.json(201);
    prueba.costo(&bodega_id(1), &id(LECHE), 3_800, 10).await;
    let dos = venta(&[linea(LECHE, 2, 450)], yape(), 900);
    vender(&t.app, &t.maria, 1, dos).await.json(201);
    assert_eq!(t.stock(LECHE).await, -2);
    let mut leche = t.anota(1, LECHE, 10).await;
    assert_eq!(leche["stock"], 8);
    t.completa(1, 4_200, None).await.json(201);
    assert_eq!(t.cuesta(LECHE).await, costo(4_200, 10));

    // 1 y 2 al sembrar, 3 al contar, 4 al vender, 5 la llegada, 6 al completar y 7 al anular.
    leche["stock"] = json!(-2);
    leche["version"] = json!(7);
    let quedo = json!({ "producto": leche, "resto": true });
    assert_eq!(t.anula(1).await.json(201), quedo);
    assert_eq!(t.cuesta(LECHE).await, costo(3_800, 10));
    assert_eq!(
        prueba.compras_anuladas().await,
        [format!("01|7|{}", celular_de(1))]
    );
    let dueno = celular_de(1);
    assert_eq!(
        prueba.libro().await[2..],
        [
            format!("llegada|-|01|unidad|10|5|{MARIA}"),
            format!("anulacion|-|01|unidad|-10|7|{dueno}")
        ]
    );
    assert_eq!(
        prueba.anotado_de_compras().await,
        [
            format!("compra_completada|{dueno}|01|-|-"),
            format!("compra_anulada|{dueno}|01|-|-")
        ]
    );
    let antes = prueba.sin_sesiones().await;
    assert_eq!(t.anula(1).await.json(200), quedo);
    assert_eq!(t.completa(1, 4_200, None).await.par(), COMPRA_ANULADA);
    assert_eq!(prueba.sin_sesiones().await, antes);
    // Lo que se vendió antes de completarla costó lo de entonces: 2 a S/ 3.80.
    assert!(
        prueba.lineas().await[0].contains("|900|760|"),
        "{:?}",
        prueba.lineas().await
    );
}

/// Se anotó dos veces y después lo contaron: anular la repetida dice que no restó, y otra vez dice lo mismo
/// aunque el stock haya cambiado.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_20_si_lo_contaron_despues_lo_dice(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let t = Tienda::nueva(&prueba).await;
    let habia = correccion(PAN, 0, 46, None);
    corregir(&t.app, &t.maria, 1, habia).await.json(201);
    for l in [1, 2] {
        t.compra(l, PAN, 50, 1_000).await;
    }
    let conto = correccion(PAN, 146, 96, Some("conteo"));
    corregir(&t.app, &t.maria, 2, conto).await.json(201);
    let r = t.anula(2).await.json(201);
    assert_eq!(
        (&r["producto"]["stock"], &r["resto"]),
        (&json!(96), &json!(false))
    );
    assert_eq!(t.cuesta(PAN).await, costo(1_000, 50));
    let seis = venta(&[linea(PAN, 6, 30)], yape(), 180);
    vender(&t.app, &t.maria, 1, seis).await.json(201);
    let r = t.anula(2).await.json(200);
    assert_eq!(
        (&r["producto"]["stock"], &r["resto"]),
        (&json!(90), &json!(false))
    );
}

/// Desde varios celulares y varios servidores a la vez: una lo hace y las demás dicen que ya estaba. De dos que
/// completan con montos distintos entra una, y la otra se entera.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_19_ca_20_a_la_vez_entra_una(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let t = Tienda::nueva(&prueba).await;
    t.anota(1, LECHE, 10).await;
    let paga = |pagado| (t.dueno.as_str(), ruta_pagado(1), lo_pagado(pagado, None));
    let distintos = [paga(4_200), paga(4_300)];
    let sale = poner_en_orden(&prueba, &t.app, distintos).await;
    assert_eq!(sale[0].json(201)["pagado"], 4_200);
    assert_eq!(sale[1].par(), COMPRA_YA_COMPLETADA);
    assert_eq!(t.cuesta(LECHE).await, costo(4_200, 10));

    let anula = || (t.dueno.as_str(), ruta_anular_compra(1), json!({}));
    let sale = poner_a_la_vez(&prueba, &t.app, (0..8).map(|_| anula()).collect()).await;
    assert_eq!(estados(&sale), [200, 200, 200, 200, 200, 200, 200, 201]);
    for r in &sale {
        let r: Value = serde_json::from_str(&r.texto).unwrap();
        assert_eq!(
            (&r["producto"]["stock"], &r["resto"]),
            (&json!(0), &json!(true))
        );
    }
    assert_eq!(t.cuesta(LECHE).await, json!(null));
    assert_eq!(prueba.libro().await.len(), 2);
}

/// Los descuadres de una compra anulada hacen fallar la comprobación que corre al terminar cada prueba, y una
/// bien anulada no. Se siembran a mano. Pasa desde ya: prueba la comprobación.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_21_cada_descuadre_de_una_compra_se_nota(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion.clone());
    let t = Tienda::nueva(&prueba).await;
    for l in [1, 2, 3] {
        t.compra(l, LECHE, 10, 3_800 + i64::from(l)).await;
    }
    // La 2 se anuló y se restó; la 1 y la 3 valen.
    prueba
        .sql(&format!(
            "UPDATE costos k SET llegada_id = m.id FROM movimientos_stock m
              WHERE m.version = k.version AND m.tipo = 'llegada';
             UPDATE bodegas SET version = 6 WHERE id = '{bodega}';
             INSERT INTO compras_anuladas (bodega_id, id, usuario_id, version)
             SELECT bodega_id, id, usuario_id, 6 FROM movimientos_stock WHERE id = '{la_2}';
             INSERT INTO movimientos_stock (bodega_id, producto_id, tipo, por_kilo, cambio, version,
                                            usuario_id, anula)
             SELECT bodega_id, producto_id, 'anulacion', por_kilo, -cambio, 6, usuario_id, id
               FROM movimientos_stock WHERE id = '{la_2}'",
            bodega = bodega_id(1),
            la_2 = llegada_id(2),
        ))
        .await;
    let soltar = || al_soltar(Prueba::nueva(conexion.clone()));
    assert_eq!(soltar(), None);
    let la_resta = "WHERE tipo = 'anulacion'";
    let vale = "llegada_id IS NULL OR NOT EXISTS (SELECT FROM compras_anuladas a
                   WHERE a.bodega_id = costos.bodega_id AND a.id = costos.llegada_id)";
    for (cambio, regreso, dice) in [
        (
            format!("UPDATE movimientos_stock SET cambio = -9 {la_resta}"),
            format!("UPDATE movimientos_stock SET cambio = -10 {la_resta}"),
            // Se nota antes el stock: el libro ya no suma lo que hay.
            "el stock no cuadra",
        ),
        (
            format!(
                "UPDATE movimientos_stock SET cambio = -9 {la_resta}; UPDATE productos SET stock = 21
                  WHERE stock = 20"
            ),
            format!(
                "UPDATE movimientos_stock SET cambio = -10 {la_resta}; UPDATE productos SET stock = 20
                  WHERE stock = 21"
            ),
            "compra 02: llegaron 10 de 01 y se restó -9 de 01",
        ),
        (
            format!("UPDATE movimientos_stock SET version = 5 {la_resta}"),
            format!("UPDATE movimientos_stock SET version = 6 {la_resta}"),
            "compra 02: se restó en la versión 5 y se anuló en la 6",
        ),
        // El libro resta una llegada que vale: solo las de `compras_anuladas` se aceptan.
        (
            format!("UPDATE movimientos_stock SET anula = '{}' {la_resta}", llegada_id(1)),
            format!("UPDATE movimientos_stock SET anula = '{}' {la_resta}", llegada_id(2)),
            "el libro resta -10 de 01 de una llegada, sin ninguna compra anulada",
        ),
        (
            format!("ALTER POLICY valen ON costos USING ({vale} OR pagado = 3802)"),
            format!("ALTER POLICY valen ON costos USING ({vale})"),
            "el costo de 3802 es de una compra anulada y la tienda lo ve",
        ),
        (
            format!("ALTER POLICY valen ON costos USING (({vale}) AND pagado <> 3801)"),
            format!("ALTER POLICY valen ON costos USING ({vale})"),
            "el costo de 3801 vale y la tienda no lo ve",
        ),
    ] {
        prueba.sql(&cambio).await;
        let fallo = soltar().unwrap_or_else(|| panic!("no se notó: {cambio}"));
        assert!(fallo.contains(dice), "{cambio}: {fallo}");
        prueba.sql(&regreso).await;
        assert_eq!(soltar(), None, "{regreso}");
    }
}

// --- CA-22 ---

/// María repite su llegada, como hace la app cuando no supo si entró, después de que el dueño la completó y
/// después de que la anuló: 200 con el producto de siempre. Lo que ve en su lista tampoco cambia al completar.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_22_maria_no_lo_nota(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let t = Tienda::nueva(&prueba).await;
    let recibido = t.anota(1, LECHE, 10).await;
    let repite = async || recibir(&t.app, &t.maria, 1, llegada(LECHE, 10)).await;
    let mira = async || listar(&t.app, &t.maria).await.json(200);
    let (sin_completar, lista) = (repite().await.texto, mira().await);
    t.completa(1, 4_200, Some(DISTRIBUIDORA)).await.json(201);
    let r = repite().await;
    assert_eq!((r.estado, &r.texto), (200, &sin_completar));
    assert_eq!(mira().await, lista);

    let anulada = t.anula(1).await.json(201);
    let r = repite().await.json(200);
    assert_eq!(r, anulada["producto"]);
    assert_eq!(r, con(con(recibido, "stock", 0), "version", 5));
    assert_eq!(t.stock(LECHE).await, 0);
    assert_eq!(prueba.libro().await.len(), 2);
    // Con otra cantidad es otro pedido, y el 409 solo lleva el producto.
    let otra = recibir(&t.app, &t.maria, 1, llegada(LECHE, 11)).await;
    choque(&otra, YA_GUARDADO, &r);
}

/// El dueño repite la suya sin monto por su ruta, ya completada con otro proveedor y ya anulada: 200, sin sumar
/// otra vez. Con otro monto, o con el monto y otro proveedor, 409 `ya_guardado`.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_22_el_dueno_repite_la_suya(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let t = Tienda::nueva(&prueba).await;
    let sin_monto = compra(llegada(PAN, 50), None, Some("Molino inventado"));
    let repite = async |cuerpo: Value| comprar(&t.app, &t.dueno, 1, cuerpo).await;
    repite(sin_monto.clone()).await.json(201);
    t.completa(1, 1_000, Some(DISTRIBUIDORA)).await.json(201);
    let con_monto = |pagado| compra(llegada(PAN, 50), Some(pagado), None);
    let corregido = con(sin_monto.clone(), "pagado", 1_000);
    let r = repite(sin_monto.clone()).await.json(200);
    assert_eq!(
        (&r["producto"]["stock"], &r["costo"]),
        (&json!(50), &costo(1_000, 50))
    );
    assert_eq!(repite(con_monto(1_000)).await.json(200), r);
    choque(&repite(con_monto(1_100)).await, YA_GUARDADO, &r["producto"]);
    choque(
        &repite(corregido.clone()).await,
        YA_GUARDADO,
        &r["producto"],
    );

    let anulada = t.anula(1).await.json(201);
    let antes = prueba.sin_sesiones().await;
    for cuerpo in [sin_monto.clone(), con_monto(1_000)] {
        let r = repite(cuerpo).await.json(200);
        assert_eq!(r["producto"], anulada["producto"]);
        assert_eq!(r["costo"], json!(null), "ese costo ya no vale");
    }
    for cuerpo in [con_monto(1_100), corregido] {
        choque(&repite(cuerpo).await, YA_GUARDADO, &anulada["producto"]);
    }
    assert_eq!(prueba.sin_sesiones().await, antes);
}

// --- CA-23 ---

/// Lo que llegó este mes: con lo de María, al completarlo y al anular otra. Cada bodega ve lo suyo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_23_la_lista_por_la_ruta(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let t = Tienda::nueva(&prueba).await;
    t.anota(1, LECHE, 6).await;
    t.compra(2, LECHE, 10, 4_200).await;
    t.compra(3, PAN, 50, 1_000).await;
    // Todas en el primer instante de este mes de Lima: así ninguna cae en otro mes que las demás.
    prueba
        .sql(
            "UPDATE movimientos_stock
                SET en = date_trunc('month', now() AT TIME ZONE 'America/Lima') AT TIME ZONE 'America/Lima'",
        )
        .await;
    let mes =
        "SELECT to_char(en AT TIME ZONE 'America/Lima', 'YYYY-MM') FROM movimientos_stock LIMIT 1";
    let mes = format!("?mes={}", prueba.filas(mes).await[0]);
    let mira = async || {
        let lista = ver_compras(&t.app, &t.dueno, &mes).await.json(200);
        let compras = lista["compras"].as_array().unwrap().iter();
        let cada = compras.map(|c| {
            let l = c["id"].as_str().unwrap().chars().last().unwrap();
            format!("{l}|{}|{}", c["pagado"], c["anoto"])
        });
        (cada.collect::<Vec<_>>(), lista["suma"].clone())
    };
    let suma = |compras: i64, pagado: i64, sin_monto: i64| json!({ "compras": compras, "pagado": pagado, "sin_monto": sin_monto });
    let filas = |cuales: &[&str]| cuales.iter().map(|f| (*f).to_owned()).collect::<Vec<_>>();
    assert_eq!(
        mira().await,
        (
            filas(&["3|1000|null", "2|4200|null", "1|null|\"María\""]),
            suma(3, 5_200, 1)
        )
    );
    t.completa(1, 1_500, None).await.json(201);
    assert_eq!(
        mira().await,
        (
            filas(&["3|1000|null", "2|4200|null", "1|1500|\"María\""]),
            suma(3, 6_700, 0)
        )
    );
    t.anula(2).await.json(201);
    assert_eq!(
        mira().await,
        (
            filas(&["3|1000|null", "1|1500|\"María\""]),
            suma(2, 2_500, 0)
        )
    );
    // Se sigue desde la última que se recibió, aunque la anularan mientras tanto.
    let sigue = format!("{mes}&despues_de={}", llegada_id(2));
    let sigue = ver_compras(&t.app, &t.dueno, &sigue).await.json(200);
    assert_eq!(sigue["compras"].as_array().unwrap().len(), 1);
    assert_eq!(sigue["compras"][0]["id"], llegada_id(1));
    let r = ver_compras(&t.app, &t.maria, &mes).await;
    assert_eq!(r.par(), SOLO_DUENO);
    let vecino = prueba.bodega_al_dia(3).await;
    let de_al_lado = ver_compras(&t.app, &vecino, &mes).await.json(200);
    assert_eq!(de_al_lado["suma"], suma(0, 0, 0));
}

// --- Lo que no se escribe ---

/// CA-13, para las compras: con el programa de verdad y la base que rechaza cada paso con un error que trae la
/// fila entera, ni lo pagado, ni el proveedor, ni quién la anotó salen en un error, en el registro o en la
/// bitácora.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn pesada_ca_13_lo_pagado_no_se_escribe(_: PgPoolOptions, conexion: PgConnectOptions) {
    const PAGADO: i64 = 7_319_083;
    const PROVEEDOR: &str = "Molino Quilcahuaman";
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let t = Tienda::nueva(&prueba).await;
    prueba
        .sql("UPDATE usuarios SET nombre = 'Huamaccto' WHERE rol = 'vendedor'")
        .await;
    for l in [1, 2] {
        t.anota(l, LECHE, 10).await;
    }
    let clave = archivo_de_clave("t4c-compras.clave", CLAVE);
    let mut programa = Programa::arrancar(
        "t4c-compras",
        &prueba.url("mb_tienda"),
        &prueba.url("mb_plataforma"),
        &[("CLAVE_PIN_ARCHIVO", &clave), ("RUST_LOG", "trace")],
    );
    programa.esperar_que_escuche();
    let put = |ruta: String, cuerpo| programa.pedir("PUT", &ruta, Some(&t.dueno), Some(cuerpo));
    let paga = |l, pagado| put(ruta_pagado(l), lo_pagado(pagado, Some(PROVEEDOR)));
    let mut errores = Vec::new();
    for tabla in ["compras", "costos", "bitacora"] {
        romper(&prueba, tabla).await;
        errores.push(paga(1, PAGADO));
        assert_eq!(errores.last().unwrap().estado, 503, "{tabla}");
        reparar(&prueba, tabla).await;
    }
    assert_eq!(paga(1, PAGADO).estado, 201);
    for tabla in ["compras_anuladas", "movimientos_stock", "bitacora"] {
        romper(&prueba, tabla).await;
        errores.push(put(ruta_anular_compra(1), json!({})));
        assert_eq!(errores.last().unwrap().estado, 503, "{tabla}");
        reparar(&prueba, tabla).await;
    }
    errores.push(paga(1, PAGADO + 1));
    errores.push(paga(9, PAGADO));
    errores.push(put(
        ruta_pagado(2),
        json!({ "pagado": PAGADO, "proveedor": PROVEEDOR.repeat(4) }),
    ));
    errores.push(put(
        ruta_pagado(2),
        json!({ "pagado": PAGADO.to_string(), "proveedor": PROVEEDOR }),
    ));
    assert_eq!(put(ruta_anular_compra(1), json!({})).estado, 201);
    errores.push(paga(1, PAGADO));
    let mut donde: Vec<String> = errores.iter().map(|r| r.texto.clone()).collect();
    assert!(errores.iter().all(|r| r.estado >= 400), "{donde:?}");
    donde.push(programa.registro());
    assert!(!donde.last().unwrap().is_empty());
    donde.extend(prueba.filas("SELECT b::text FROM bitacora b").await);
    for texto in donde {
        for secreto in [&PAGADO.to_string(), "Quilcahuaman", "Huamaccto"] {
            assert!(!texto.contains(secreto), "{secreto}: {texto}");
        }
    }
}
