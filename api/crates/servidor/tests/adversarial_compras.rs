//! Spec 023, ataque a las compras (A2c): completar lo pagado, anular una compra y su lista. Las metas: un stock o
//! un costo que no cuadre con su historia, una ganancia ya calculada que cambie, que María vea o deduzca lo que
//! hizo el dueño, sumar o restar dos veces, y que el dueño no pueda corregir una compra.
//!
//! La bodega 1 es la de los ejemplos y María es su vendedora 1. Al soltar cada [`Prueba`] se comprueba, además,
//! que el stock es la suma de su libro y qué costos ve la tienda.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use axum::Router;
use comun::compras::*;
use comun::panel::{bodega_id, celular_de};
use comun::pin::{RelojDetenido, fuera};
use comun::solo_ver::SOLO_VER;
use comun::vendedores::*;
use comun::*;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

const LECHE: u32 = 1;
const PAN: u32 = 2;

/// Un código de barras que vale: «Editar» lo envía y el servidor mira su última cifra.
fn con_control(p: u32) -> String {
    let doce = format!("77500000{p:04}");
    let suma: u32 = (doce.bytes().zip([1, 3].into_iter().cycle()))
        .map(|(cifra, vale)| u32::from(cifra - b'0') * vale)
        .sum();
    format!("{doce}{}", (10 - suma % 10) % 10)
}

/// Una bodega al día, con su dueño y con María, y una leche de S/ 4.50 que costaba S/ 3.80.
struct Tienda {
    n: u32,
    app: Router,
    dueno: String,
    maria: String,
}

impl Tienda {
    async fn nueva(prueba: &Prueba) -> Self {
        Self::numero(prueba, 1, MARIA).await
    }

    async fn numero(prueba: &Prueba, n: u32, de_maria: &str) -> Self {
        let dueno = prueba.bodega_al_dia(n).await;
        prueba.con_vendedor(n, n, ("María", de_maria)).await;
        let maria = prueba.abierta_en(de_maria, 50 + n, 50 + n).await;
        let t = Self {
            n,
            app: prueba.servidor(CLAVE),
            dueno,
            maria,
        };
        t.pone(prueba, LECHE, "Leche", 450).await;
        prueba.costo(&bodega_id(n), &id(LECHE), 3_800, 10).await;
        t
    }

    async fn pone(&self, prueba: &Prueba, p: u32, nombre: &str, precio: i64) {
        let codigo = con_control(p);
        prueba
            .producto(
                &bodega_id(self.n),
                &id(p),
                &codigo,
                nombre,
                "unidad",
                precio,
            )
            .await;
    }

    async fn anota(&self, l: u32, p: u32, cantidad: i64) -> Value {
        let pedido = llegada(p, cantidad);
        recibir(&self.app, &self.maria, l, pedido).await.json(201)
    }

    async fn compra(&self, l: u32, p: u32, cantidad: i64, pagado: i64) {
        let pedido = compra(llegada(p, cantidad), Some(pagado), None);
        comprar(&self.app, &self.dueno, l, pedido).await.json(201);
    }

    async fn completa(&self, l: u32, pagado: i64) -> Respuesta {
        completar(&self.app, &self.dueno, l, pagado, None).await
    }

    async fn anula(&self, l: u32) -> Respuesta {
        anular_compra(&self.app, &self.dueno, l).await
    }

    async fn vende(&self, v: u32, p: u32, cantidad: i64, precio: i64) {
        let cuerpo = venta(&[linea(p, cantidad, precio)], yape(), cantidad * precio);
        vender(&self.app, &self.maria, v, cuerpo).await.json(201);
    }

    /// Stock, si está contado y lo que cuesta: lo pagado y por cuántos.
    async fn como_esta(&self, p: u32) -> (i64, bool, Option<(i64, i64)>) {
        let visto = ver_con_costo(&self.app, &self.dueno, p).await.json(200);
        let (producto, costo) = (&visto["producto"], &visto["costo"]);
        let costo = costo.as_object().map(|c| {
            (
                c["pagado"].as_i64().unwrap(),
                c["cantidad"].as_i64().unwrap(),
            )
        });
        let contado = producto["contado"].as_bool().unwrap();
        (producto["stock"].as_i64().unwrap(), contado, costo)
    }

    /// Lo guarda como `forma`, con lo demás igual.
    async fn cambia_a(&self, p: u32, forma: &str) {
        let visto = ver_con_costo(&self.app, &self.dueno, p).await.json(200);
        let cuerpo = con(self.igual(&visto["producto"]), "se_vende_por", forma);
        guardar(&self.app, &self.maria, &id(p), cuerpo)
            .await
            .json(200);
    }

    /// Lo que envía «Editar» sin haber cambiado nada.
    #[allow(clippy::unused_self)]
    fn igual(&self, producto: &Value) -> Value {
        json!({
            "codigo": producto["codigo"], "nombre": producto["nombre"], "precio": producto["precio"],
            "se_vende_por": producto["se_vende_por"], "edicion": producto["edicion"],
        })
    }

    /// La ganancia de la semana, para que no importe la medianoche, y cuánto se vendió sin saber su costo.
    async fn gano(&self) -> (Option<i64>, i64) {
        let r = ver_resumen_dueno(&self.app, &self.dueno).await.json(200);
        let semana = &r["de_7_dias"];
        (
            semana["ganancia"].as_i64(),
            semana["sin_costo"].as_i64().unwrap(),
        )
    }
}

// --- Un costo que ya no vale ---

/// «Editar» quedó abierto con el costo de una compra que se anula en medio. Lo que el dueño escriba viendo ese
/// costo no se guarda, también si las dos cosas llegan a la vez; con lo que hay ahora, sí. Lo escrito a mano antes
/// de anular se queda, y guardar solo el nombre no revive el costo anulado.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn editar_viendo_el_costo_de_una_compra_que_se_anula(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let t = Tienda::nueva(&prueba).await;
    t.compra(1, LECHE, 10, 4_200).await;
    let visto = ver_con_costo(&t.app, &t.dueno, LECHE).await.json(200);
    let datos = t.igual(&visto["producto"]);
    let anulada = t.anula(1).await.json(201);
    let de_la_anulada = Some((4_200, 10));
    for costo in [420, 430] {
        let r = cambiar_costo(&t.app, &t.dueno, LECHE, datos.clone(), costo, de_la_anulada).await;
        choque(&r, PRODUCTO_CAMBIADO, &anulada["producto"]);
    }
    // Si escribió justo lo que vale ahora, no hay nada que preguntar ni que agregar.
    cambiar_costo(&t.app, &t.dueno, LECHE, datos.clone(), 380, de_la_anulada)
        .await
        .json(200);
    let otro = con(datos.clone(), "nombre", "Leche entera");
    guardar(&t.app, &t.dueno, &id(LECHE), otro.clone())
        .await
        .json(200);
    assert_eq!(t.como_esta(LECHE).await, (0, true, Some((3_800, 10))));
    let datos = con(otro, "edicion", 2);
    cambiar_costo(
        &t.app,
        &t.dueno,
        LECHE,
        datos.clone(),
        430,
        Some((3_800, 10)),
    )
    .await
    .json(200);
    assert_eq!(t.como_esta(LECHE).await.2, Some((430, 1)));

    // A la vez. Primero se anula: escribir viendo la anulada, 409. Primero se escribe: queda lo escrito.
    let candados = fuera(&prueba).await;
    for (l, primero_anula) in [(2, true), (3, false)] {
        t.compra(l, LECHE, 10, 4_200).await;
        let escribe = json!({
            "datos": datos, "costo": 500, "costo_visto": { "pagado": 4_200, "cantidad": 10 },
        });
        let escribe = Encargo::json("PUT", ruta_dueno(LECHE), escribe);
        let anula = Encargo::json("PUT", ruta_anular_compra(l), json!({}));
        let mut pedidos = [anula, escribe];
        if !primero_anula {
            pedidos.reverse();
        }
        let otro = prueba.servidor(CLAVE);
        let [a, b] = pedidos;
        let de = Some(t.dueno.clone());
        let pedidos = [(t.app.clone(), de.clone(), a), (otro, de, b)];
        let (r, cruzados) = uno_tras_otro(&prueba, &candados, &[1], pedidos).await;
        assert!(cruzados, "llegada {l}");
        if primero_anula {
            assert_eq!((r[0].estado, r[1].estado), (201, 409), "{}", r[1].texto);
            assert_eq!(t.como_esta(LECHE).await.2, Some((430, 1)));
        } else {
            assert_eq!((r[0].estado, r[1].estado), (200, 201), "{}", r[1].texto);
            assert_eq!(t.como_esta(LECHE).await.2, Some((500, 1)));
        }
    }
}

/// Se vendieron 14 sin contar y llegan 50 (`al_recibir`, en la misma versión); pasa a kilo y llegan 2 kilos; vuelve
/// a unidad, se venden 5 y llegan 10. Anulándolas en cualquier orden queda lo mismo: solo resta la última, y el
/// costo es siempre el de la última que vale en la forma de hoy.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn anular_en_cualquier_orden_tras_ir_y_volver(_: PgPoolOptions, conexion: PgConnectOptions) {
    const ORDENES: [[u32; 3]; 6] = [
        [1, 2, 3],
        [1, 3, 2],
        [2, 1, 3],
        [2, 3, 1],
        [3, 1, 2],
        [3, 2, 1],
    ];
    let prueba = Prueba::nueva(conexion);
    let t = Tienda::nueva(&prueba).await;
    for (n, orden) in (0..).zip(ORDENES) {
        let (p, l) = (10 + n, |k: u32| 10 * (n + 1) + k);
        t.pone(&prueba, p, "Pan", 30).await;
        prueba.costo(&bodega_id(1), &id(p), 15, 1).await;
        t.vende(2 * n, p, 14, 30).await;
        t.anota(l(1), p, 50).await;
        t.completa(l(1), 1_000).await.json(201);
        assert_eq!(t.como_esta(p).await, (50, true, Some((1_000, 50))));
        t.cambia_a(p, "kilo").await;
        assert_eq!(t.como_esta(p).await, (0, false, None));
        let dos_kilos = con(llegada(p, 2_000), "se_vende_por", "kilo");
        comprar(&t.app, &t.dueno, l(2), compra(dos_kilos, Some(900), None))
            .await
            .json(201);
        t.cambia_a(p, "unidad").await;
        t.vende(2 * n + 1, p, 5, 30).await;
        t.compra(l(3), p, 10, 250).await;
        assert_eq!(t.como_esta(p).await, (10, true, Some((250, 10))));

        let (mut stock, mut valen) = (10, vec![1, 2, 3]);
        for k in orden {
            let r = t.anula(l(k)).await.json(201);
            valen.retain(|v| *v != k);
            if k == 3 {
                stock = 0;
            }
            assert_eq!(r["resto"], k == 3, "{orden:?}, la {k}");
            let costo = match valen.iter().rev().find(|v| **v != 2) {
                Some(3) => (250, 10),
                Some(1) => (1_000, 50),
                _ => (15, 1),
            };
            assert_eq!(
                t.como_esta(p).await,
                (stock, true, Some(costo)),
                "{orden:?}, la {k}"
            );
        }
        // El del kilo tampoco vale ya.
        t.cambia_a(p, "kilo").await;
        assert_eq!(t.como_esta(p).await, (0, false, None), "{orden:?}");
    }
}

// --- Lo ya ganado ---

/// Completar y anular no cambian ninguna ganancia ya calculada; anular después una venta de antes quita justo lo
/// que esa venta sumó, y lo que se vende luego usa el costo que vale. Una venta sin costo sigue sin él.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn lo_ya_ganado_no_cambia(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let t = Tienda::nueva(&prueba).await;
    t.pone(&prueba, PAN, "Pan", 30).await;
    t.compra(1, LECHE, 10, 4_200).await;
    t.anota(2, PAN, 50).await;
    // 2 leches a S/ 4.20 y 10 panes que no se sabe cuánto costaron.
    t.vende(1, LECHE, 2, 450).await;
    t.vende(2, PAN, 10, 30).await;
    assert_eq!(t.gano().await, (Some(60), 300));
    let (lineas, resumen) = (
        prueba.lineas().await,
        ver_resumen(&t.app, &t.maria).await.texto,
    );
    t.completa(2, 1_000).await.json(201);
    assert_eq!(t.gano().await, (Some(60), 300));
    t.anula(1).await.json(201);
    t.anula(2).await.json(201);
    assert_eq!(t.gano().await, (Some(60), 300));
    assert_eq!(prueba.lineas().await, lineas);
    assert_eq!(ver_resumen(&t.app, &t.maria).await.texto, resumen);

    t.vende(3, LECHE, 1, 450).await;
    t.vende(4, PAN, 1, 30).await;
    assert_eq!(t.gano().await, (Some(60 + 70), 330));
    // La de 2 leches ya no se hizo: se van sus 60, y el stock las devuelve sin la compra anulada.
    let r = anular(&t.app, &t.maria, 1).await;
    assert_eq!(r.estado, 201, "{}", r.texto);
    assert_eq!(t.gano().await, (Some(70), 330));
    assert_eq!(t.como_esta(LECHE).await, (-1, true, Some((3_800, 10))));
    anular(&t.app, &t.maria, 2).await.json(201);
    assert_eq!(t.gano().await, (Some(70), 30));
    assert_eq!(t.como_esta(PAN).await, (-1, true, None));
}

// --- Lo que ve María ---

/// Sin los números de versión: se saltan uno cuando el dueño guarda cualquier cosa, también un gasto.
fn sin_versiones(texto: &str) -> Value {
    fn quita(valor: &mut Value) {
        match valor {
            Value::Object(campos) => {
                campos.remove("version");
                campos.values_mut().for_each(quita);
            }
            Value::Array(todos) => todos.iter_mut().for_each(quita),
            _ => {}
        }
    }
    let mut valor = serde_json::from_str(texto).unwrap();
    quita(&mut valor);
    valor
}

/// Dos bodegas iguales. En una el dueño completa la llegada de María con su proveedor, anula otra y completa otra
/// con lo que valía; en la otra solo corrige el stock a mano. María, haciendo lo mismo en las dos, recibe lo mismo
/// en todo lo que puede pedir: ni ve ni deduce una compra, lo pagado o que se anuló.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn maria_no_distingue_lo_que_hizo_el_dueno(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let una = Tienda::numero(&prueba, 1, MARIA).await;
    let otra = Tienda::numero(&prueba, 3, ROSA).await;
    let ahora = reloj();
    let mut visto = [Vec::new(), Vec::new()];
    for (t, visto) in [&una, &otra].into_iter().zip(&mut visto) {
        // Los identificadores nacen en el celular y son de cada bodega: con otros, nada cambia.
        let de = 100 * t.n;
        let precio = con(llegada(LECHE, 6), "precio", 460);
        recibir(&t.app, &t.maria, de + 1, precio.clone())
            .await
            .json(201);
        t.anota(de + 2, LECHE, 10).await;
        let hecha = hecha_a_las(venta(&[linea(LECHE, 2, 460)], yape(), 920), ahora);
        vender(&t.app, &t.maria, de, hecha).await.json(201);
        if t.n == 1 {
            let r = completar(
                &t.app,
                &t.dueno,
                de + 1,
                2_640,
                Some("Distribuidora de ejemplo"),
            )
            .await;
            r.json(201);
            t.completa(de + 2, 4_200).await.json(201);
            t.anula(de + 2).await.json(201);
        } else {
            let a_mano = correccion(LECHE, 14, 4, Some("conteo"));
            corregir(&t.app, &t.dueno, de, a_mano).await.json(201);
        }
        let pide = async |metodo, ruta: String, cuerpo| {
            let r = pedir(&t.app, metodo, &ruta, Some(&t.maria), cuerpo).await;
            (r.estado, sin_versiones(&r.texto))
        };
        let desde = "/v1/productos?desde=0".to_owned();
        for ruta in ["/v1/productos", &desde, "/v1/resumen", "/v1/clientes"] {
            visto.push(pide("GET", ruta.to_owned(), None).await);
        }
        // Repite las suyas, igual y con otra cantidad, y prueba las rutas del dueño.
        for (l, cuerpo) in [
            (1, precio.clone()),
            (1, con(precio, "cantidad", 7)),
            (1, llegada(LECHE, 6)),
            (2, llegada(LECHE, 10)),
            (2, llegada(LECHE, 11)),
            (2, llegada(PAN, 10)),
        ] {
            visto.push(pide("PUT", ruta_llegada(de + l), Some(cuerpo)).await);
        }
        for l in [1, 2, 9] {
            let suya = compra(llegada(LECHE, 10), None, None);
            visto.push(pide("PUT", ruta_compra(de + l), Some(suya)).await);
            visto.push(pide("PUT", ruta_pagado(de + l), Some(lo_pagado(1, None))).await);
            visto.push(pide("PUT", ruta_anular_compra(de + l), Some(json!({}))).await);
        }
        visto.push(pide("GET", ruta_dueno(LECHE), None).await);
        visto.push(
            pide(
                "GET",
                format!("{COMPRAS}?despues_de={}", llegada_id(de + 2)),
                None,
            )
            .await,
        );
        // Vende otra vez y anula la de antes: con dos costos distintos por detrás.
        let otra_vez = hecha_a_las(venta(&[linea(LECHE, 1, 460)], yape(), 460), ahora);
        visto.push(
            pide(
                "PUT",
                ruta_venta(de + 1),
                Some(con(otra_vez, "hora", ahora)),
            )
            .await,
        );
        visto.push(pide("PUT", ruta_anulacion(de), Some(json!({}))).await);
        visto.push(pide("GET", "/v1/resumen".to_owned(), None).await);
    }
    let [una, otra] = visto;
    for (n, (a, b)) in una.iter().zip(&otra).enumerate() {
        // Lo único que puede diferir es el identificador que ella misma puso.
        let igual = |(estado, v): &(u16, Value)| {
            let texto = v.to_string().replace("-000000000300", "-000000000100");
            (*estado, texto.replace("-000000000301", "-000000000101"))
        };
        assert_eq!(igual(a), igual(b), "pedido {n}");
    }
}

// --- Mientras espera el candado ---

/// Completar y anular ya están esperando su turno y en medio vence la bodega, liberan el número del dueño, o
/// el producto cambia de forma. Nada queda a medias, y repetir lo mismo después hace lo que faltó, una sola vez.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn lo_que_cambia_mientras_espera_su_turno(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let t = Tienda::nueva(&prueba).await;
    let candados = fuera(&prueba).await;
    let hoy = "((now() AT TIME ZONE 'America/Lima')::date)::timestamp AT TIME ZONE 'America/Lima'";
    let vence = format!(
        "UPDATE bodegas SET prueba_hasta = {hoy} - interval '40 days', pago_hasta = NULL,
                suscripcion_en = now() - interval '35 days' WHERE id = '{}'",
        bodega_id(1)
    );
    let suelta = format!(
        "UPDATE usuarios SET activo = false WHERE celular = '{}'",
        celular_de(1)
    );
    for (l, cambia) in [(1, &vence), (2, &suelta)] {
        t.anota(l, LECHE, 10).await;
        for (ruta, cuerpo) in [
            (ruta_pagado(l), lo_pagado(4_200, None)),
            (ruta_anular_compra(l), json!({})),
        ] {
            let antes = prueba.sin_sesiones().await;
            let mut candado = candados.begin().await.unwrap();
            sqlx::raw_sql("SELECT id FROM bodegas FOR UPDATE")
                .execute(&mut *candado)
                .await
                .unwrap();
            let mut reloj = RelojDetenido::nuevo();
            let (app, token, a_donde) = (t.app.clone(), t.dueno.clone(), ruta.clone());
            let pedido = tokio::spawn(async move { poner(&app, &token, &a_donde, cuerpo).await });
            let pedido = vec![pedido];
            assert!(
                reloj.se_detienen_de("mb_%", &prueba, 1, &pedido).await,
                "{ruta}"
            );
            sqlx::raw_sql(sqlx::AssertSqlSafe(cambia.as_str()))
                .execute(&mut *candado)
                .await
                .unwrap();
            candado.commit().await.unwrap();
            let r = reloj.hasta_el_ultimo(&prueba, pedido).await.remove(0);
            if l == 1 {
                assert_eq!(r.par(), SOLO_VER, "{ruta}");
                prueba.al_dia(&bodega_id(1)).await;
            } else {
                assert_eq!(r.estado, 401, "{ruta}: {}", r.texto);
                prueba.sql(&suelta.replace("false", "true")).await;
            }
            let sin_bodega = |foto: Vec<String>| {
                foto.into_iter()
                    .filter(|f| !f.starts_with("bodegas "))
                    .collect::<Vec<_>>()
            };
            assert_eq!(
                sin_bodega(prueba.sin_sesiones().await),
                sin_bodega(antes),
                "{ruta}"
            );
        }
        t.completa(l, 4_200).await.json(201);
        assert_eq!(t.anula(l).await.json(201)["resto"], true);
        t.anula(l).await.json(200);
        assert_eq!(t.como_esta(LECHE).await, (0, true, Some((3_800, 10))));
    }

    // Quitan a María y el producto pasa a kilo, y enseguida se completa o se anula lo que ella anotó.
    for (l, completa) in [(3, true), (4, false)] {
        t.anota(l, LECHE, 10).await;
        let visto = ver_con_costo(&t.app, &t.dueno, LECHE).await.json(200);
        let a_kilo = con(t.igual(&visto["producto"]), "se_vende_por", "kilo");
        let a_kilo = Encargo::json("PUT", format!("/v1/productos/{}", id(LECHE)), a_kilo);
        let hace = if completa {
            Encargo::json("PUT", ruta_pagado(l), lo_pagado(4_200, None))
        } else {
            Encargo::json("PUT", ruta_anular_compra(l), json!({}))
        };
        let de = Some(t.dueno.clone());
        let pedidos = [
            (t.app.clone(), de.clone(), a_kilo),
            (prueba.servidor(CLAVE), de, hace),
        ];
        let (r, cruzados) = uno_tras_otro(&prueba, &candados, &[1], pedidos).await;
        assert!(cruzados, "llegada {l}");
        assert_eq!((r[0].estado, r[1].estado), (200, 201), "{}", r[1].texto);
        assert_eq!(t.como_esta(LECHE).await, (0, false, None), "llegada {l}");
        t.cambia_a(LECHE, "unidad").await;
        let costo = Some((4_200, 10));
        assert_eq!(t.como_esta(LECHE).await, (0, false, costo), "llegada {l}");
    }
    quitar(&t.app, &t.dueno, 1).await.json(200);
    // Sigue diciendo quién la anotó, y repetir lo pagado no agrega nada.
    assert_eq!(t.completa(3, 4_200).await.json(200)["anoto"], "María");
    t.anula(3).await.json(201);
    assert_eq!(t.como_esta(LECHE).await, (0, false, Some((3_800, 10))));
}

// --- La lista ---

/// 120 llegadas y se bajaron 50. Se anulan la última recibida, unas de antes y toda la página siguiente: lo que
/// sigue trae las que faltan, sin saltar ni repetir ninguna, y la suma dice las que quedan.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn seguir_la_lista_cuando_anulan_la_pagina_entera(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let t = Tienda::nueva(&prueba).await;
    for l in 1..=120 {
        t.compra(l, LECHE, 1, 100).await;
    }
    prueba
        .sql(
            "UPDATE movimientos_stock
                SET en = date_trunc('month', now() AT TIME ZONE 'America/Lima') AT TIME ZONE 'America/Lima'",
        )
        .await;
    let mes =
        "SELECT to_char(en AT TIME ZONE 'America/Lima', 'YYYY-MM') FROM movimientos_stock LIMIT 1";
    let mes = prueba.filas(mes).await.remove(0);
    let sigue = async |despues_de: Option<u32>| {
        let desde = despues_de.map(|l| format!("&despues_de={}", llegada_id(l)));
        let consulta = format!("?mes={mes}{}", desde.unwrap_or_default());
        ver_compras(&t.app, &t.dueno, &consulta).await.json(200)
    };
    let cuales = |lista: &Value| -> Vec<u32> {
        let compras = lista["compras"].as_array().unwrap().iter();
        compras
            .map(|c| c["id"].as_str().unwrap()[24..].parse().unwrap())
            .collect()
    };
    let primera = sigue(None).await;
    let vistas = cuales(&primera);
    assert_eq!((vistas.len(), &primera["hay_mas"]), (50, &json!(true)));
    let ultima = *vistas.last().unwrap();
    assert_eq!(vistas, (ultima..=120).rev().collect::<Vec<_>>());
    // La última recibida, tres de más arriba y las 50 que seguían.
    for l in (ultima - 50..=ultima).chain([100, 101, 120]) {
        t.anula(l).await.json(201);
    }
    let resto = sigue(Some(ultima)).await;
    assert_eq!(cuales(&resto), (1..ultima - 50).rev().collect::<Vec<_>>());
    assert_eq!(resto["hay_mas"], false);
    let suma = json!({ "compras": 66, "pagado": 6_600, "sin_monto": 0 });
    assert_eq!((&resto["suma"], &sigue(None).await["suma"]), (&suma, &suma));
    for l in 1..ultima - 50 {
        t.anula(l).await.json(201);
    }
    let nada = sigue(Some(ultima)).await;
    assert_eq!((cuales(&nada), &nada["hay_mas"]), (vec![], &json!(false)));
    assert_eq!(t.como_esta(LECHE).await.0, 46);
}

// --- Corregir una compra ---

/// Lo decidido al corregir un monto (`valores.md`, «Anular»). El dueño escribió S/ 100.00 en vez de S/ 10.00 y se da
/// cuenta después de que contaron los 96 panes y de que llegó otra entrega. Anular no resta, porque ya contaron, y
/// anotar otra vez sí suma: por eso la app avisa que después hay que corregir cuánto hay. El costo de hoy pasa a ser
/// el de la que se anotó última, aunque la entrega sea vieja: se aceptó, y se corrige en «Editar».
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn corregir_un_monto_despues_de_contar_duplica_el_stock(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let t = Tienda::nueva(&prueba).await;
    t.pone(&prueba, PAN, "Pan francés", 30).await;
    let habia = correccion(PAN, 0, 46, None);
    corregir(&t.app, &t.maria, 1, habia).await.json(201);
    t.anota(1, PAN, 50).await;
    t.completa(1, 10_000).await.json(201);
    let contaron = correccion(PAN, 96, 96, Some("conteo"));
    corregir(&t.app, &t.maria, 2, contaron).await.json(201);
    t.compra(2, PAN, 50, 1_200).await;
    assert_eq!(t.como_esta(PAN).await, (146, true, Some((1_200, 50))));

    assert_eq!(t.completa(1, 1_000).await.par(), COMPRA_YA_COMPLETADA);
    let r = t.anula(1).await.json(201);
    assert_eq!(
        (&r["resto"], &r["producto"]["stock"]),
        (&json!(false), &json!(146))
    );
    t.compra(3, PAN, 50, 1_000).await;
    // Hay 146, y la app dice 196 hasta que lo corrijan.
    assert_eq!(t.como_esta(PAN).await, (196, true, Some((1_000, 50))));
}
