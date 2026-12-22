//! Ataques a vender por kilo, por monto y «Otro monto» por la ruta (spec 008): medios céntimos y
//! medios gramos, productos que cambian de forma sin parar, toneladas bajo cero, costos imposibles y
//! líneas escritas con trampa.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::collections::BTreeMap;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, header};
use comun::*;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

const OTRA_BODEGA: &str = "0b0de6a0-0000-4000-8000-00000000000b";
const OTRO_CELULAR: &str = "900480318";
const NADA: [&str; 0] = [];
const PAPA: u32 = 4;
const PAN: u32 = 3;

/// Azar que se repite: el mismo en cada corrida.
struct Azar(u64);

impl Azar {
    /// De 0 a `tope` − 1.
    fn hasta(&mut self, tope: i64) -> i64 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        i64::try_from((self.0 >> 33) % u64::try_from(tope).unwrap()).unwrap()
    }

    fn uno_de<T: Copy>(&mut self, varios: &[T]) -> T {
        varios[usize::try_from(self.hasta(i64::try_from(varios.len()).unwrap())).unwrap()]
    }
}

/// Pan a S/ 0.30 y papa a S/ 3.50 el kilo, sin contar, en una bodega de hace 30 días.
async fn sembrar(prueba: &Prueba, bodega: &str, formas: [&str; 2]) {
    for (n, nombre, forma, precio) in [
        (PAN, "Pan inventado", formas[0], 30),
        (PAPA, "Papa inventada", formas[1], 350),
    ] {
        let codigo = format!("24138600{n:05}");
        prueba
            .producto(bodega, &id(n), &codigo, nombre, forma, precio)
            .await;
    }
    prueba
        .sql(&format!(
            "UPDATE bodegas SET creada_en = now() - interval '30 days' WHERE id = '{bodega}'"
        ))
        .await;
}

async fn con_mostrador(prueba: &Prueba) -> (Router, String) {
    let (app, token) = tienda(prueba).await;
    sembrar(prueba, BODEGA, ["unidad", "kilo"]).await;
    (app, token)
}

async fn otra_bodega(prueba: &Prueba, formas: [&str; 2]) -> String {
    prueba.cuenta(OTRA_BODEGA, OTRO_CELULAR).await;
    sembrar(prueba, OTRA_BODEGA, formas).await;
    prueba.sesion(OTRO_CELULAR, DISPOSITIVO, 3).await
}

/// El producto `n` como se ve ahora.
async fn ahora(app: &Router, token: &str, n: u32) -> Value {
    let lista = listar(app, token).await.json(200);
    let productos = lista["productos"].as_array().unwrap();
    productos.iter().find(|p| p["id"] == id(n)).unwrap().clone()
}

/// Lo que se escribe al editar uno que se ve como `hoy`. Conserva su código propio.
fn edicion(hoy: &Value, precio: i64, forma: &str) -> Value {
    json!({
        "codigo": null, "nombre": hoy["nombre"], "se_vende_por": forma, "precio": precio,
        "edicion": hoy["edicion"],
    })
}

async fn editar(app: &Router, token: &str, n: u32, precio: i64, forma: &str) -> Value {
    let hoy = ahora(app, token, n).await;
    guardar(app, token, &id(n), edicion(&hoy, precio, forma))
        .await
        .json(200)
}

/// Al más cercano, y la mitad sube. Con números que no se desbordan y sin nada de `dominio`.
fn dividido(arriba: i128, abajo: i128) -> i64 {
    let (entero, sobra) = (arriba / abajo, arriba % abajo);
    i64::try_from(entero + i128::from(sobra * 2 >= abajo)).unwrap()
}

/// Regla 6 con el último costo de la forma en que se vendió cada línea, anotado antes de esa venta.
/// Da las que guardaron otro.
async fn costos_malos(prueba: &Prueba) -> Vec<String> {
    prueba
        .filas(
            "SELECT concat_ws('|', v.id, l.numero, l.modo, l.costo, c.costo)
               FROM ventas v
               JOIN venta_lineas l ON l.bodega_id = v.bodega_id AND l.venta_id = v.id
               LEFT JOIN LATERAL (
                   SELECT (2 * c.pagado * l.cantidad + c.cantidad) / (2 * c.cantidad) AS costo
                     FROM costos c
                    WHERE c.bodega_id = v.bodega_id AND c.producto_id = l.producto_id
                      AND c.por_kilo = (l.modo IN ('peso', 'monto')) AND c.version < v.version
                    ORDER BY c.version DESC LIMIT 1) c ON true
              WHERE l.costo IS DISTINCT FROM c.costo",
        )
        .await
}

// --- Dinero ---

/// 3 000 líneas puestas a propósito a un gramo o a un céntimo de la mitad justa, con precios de un
/// céntimo a S/ 99 999.99. La base repite la cuenta con otra fórmula: si no coincidiera en una sola,
/// esa venta no entraría nunca.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn en_la_mitad_justa_el_servidor_y_la_base_dicen_lo_mismo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let mut azar = Azar(8);
    let precios = [
        1, 2, 3, 7, 8, 16, 125, 350, 499, 500, 501, 999, 1_000, 1_001, 1_250, 2_200, 9_999, 32_767,
        900_000, 9_999_999,
    ];
    let mut esperadas = Vec::new();
    for v in 1..=15 {
        let (mut lineas, mut suma) = (Vec::new(), 0);
        while lineas.len() < 200 {
            let precio = match azar.hasta(3) {
                0 => 1 + azar.hasta(9_999_999),
                1 => 1 + azar.hasta(3_000),
                _ => azar.uno_de(&precios),
            };
            let medios = 2 * azar.hasta(2_000) + 1;
            let vecino = azar.hasta(3) - 1;
            let por_gramos = azar.hasta(2) == 0;
            // Lo que se pide cae en «algo y medio», o a uno de ahí.
            let (gramos, importe) = if por_gramos {
                let gramos = medios * 500 / precio + vecino;
                (gramos, dividido(i128::from(gramos * precio), 1_000))
            } else {
                let monto = medios * precio / 2_000 + vecino;
                (
                    dividido(i128::from(monto * 1_000), precio.into()).max(1),
                    monto,
                )
            };
            // Sin pasar los topes de la línea ni, entre todas, el de la venta.
            if !(1..=999_999).contains(&gramos) || !(1..=400_000).contains(&importe) {
                continue;
            }
            suma += importe;
            let (modo, linea) = if por_gramos {
                ("peso", por_peso(PAPA, gramos, precio))
            } else {
                ("monto", por_monto(PAPA, importe, precio))
            };
            lineas.push(linea);
            let numero = lineas.len();
            esperadas.push(format!(
                "{v:02}.{numero}|{modo}|04|{gramos}|{precio}|350|{importe}"
            ));
        }
        let (pago, total) = match v % 2 {
            0 => (yape(), suma),
            _ => (efectivo(99_999_999), suma - suma % 10),
        };
        let guardada = vender(&app, &token, v, venta(&lineas, pago, total)).await;
        assert_eq!(guardada.json(201)["total"], total, "{v}");
    }
    let guardadas = prueba.lineas_enteras().await;
    assert_eq!(guardadas.len(), 3_000);
    for (fila, esperada) in guardadas.iter().zip(&esperadas) {
        assert!(fila.starts_with(&format!("{esperada}|-|")), "{fila}");
    }
}

/// Lo más caro que se puede anotar: un gramo por S/ 99 999.99. Vender una tonelada no cabe en
/// ninguna ganancia razonable, pero la venta entra, y quien vende recibe lo mismo que en una bodega
/// sin costos.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn un_costo_descomunal_no_frena_la_venta_ni_se_nota(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = con_mostrador(&prueba).await;
    let ajeno = otra_bodega(&prueba, ["unidad", "kilo"]).await;
    let un_gramo = con(llegada(PAPA, 1), "se_vende_por", "kilo");
    for (token, pagado) in [(&dueno, Some(9_999_999)), (&ajeno, None)] {
        comprar(&app, token, 1, compra(un_gramo.clone(), pagado, None))
            .await
            .json(201);
    }
    let costos = "SELECT concat_ws('|', count(costo), min(costo), max(costo)) FROM venta_lineas
                   GROUP BY bodega_id ORDER BY bodega_id";
    for (v, lineas, total) in [
        (1, vec![por_peso(PAPA, 999_999, 1); 200], 200_000),
        (2, vec![por_monto(PAPA, 1_000, 1); 1], 0),
        (3, vec![por_monto(PAPA, 999, 1); 200], 199_800),
        (4, vec![por_peso(PAPA, 1, 9_999_999); 200], 2_000_000),
    ] {
        let mut textos = Vec::new();
        for token in [&dueno, &ajeno] {
            let cuerpo = venta(&lineas, yape(), total);
            let respuesta = vender(&app, token, v, cuerpo).await;
            textos.push((respuesta.estado, respuesta.texto));
        }
        assert_eq!(textos[0], textos[1], "{v}");
        // Un millón de gramos justos no entra; lo demás, sí.
        assert_eq!(textos[0].0, if v == 2 { 422 } else { 201 }, "{v}");
    }
    assert_eq!(
        prueba.filas(costos).await,
        ["600|9999999|9999989000001", "0"]
    );
    assert_eq!(costos_malos(&prueba).await, NADA);
}

// --- Stock ---

/// 200 pesadas de 999.999 kilos dejan el stock 200 toneladas bajo cero, diez veces más de lo que
/// nadie puede contar. Aun así se corrige, se recibe y se cambia de forma, y el libro cuadra.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn toneladas_bajo_cero_se_pueden_arreglar(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let hundir = async |v: u32| {
        let lineas = vec![por_peso(PAPA, 999_999, 350); 200];
        let cuerpo = venta(&lineas, yape(), 70_000_000);
        vender(&app, &token, v, cuerpo).await.json(201)["productos"][0].clone()
    };
    let kilo = |cuerpo: Value| con(cuerpo, "se_vende_por", "kilo");
    const HUNDIDO: i64 = -199_999_800;

    // Sin contar: contar por primera vez, y luego recibir.
    assert_eq!(hundir(1).await["stock"], HUNDIDO);
    let cuenta = kilo(correccion(PAPA, HUNDIDO, 9_999_999, None));
    let papa = corregir(&app, &token, 1, cuenta).await.json(201);
    assert_eq!(papa["stock"], 9_999_999);
    // Contado y bajo cero: la llegada solo suma.
    assert_eq!(hundir(2).await["stock"], HUNDIDO + 9_999_999);
    let papa = recibir(&app, &token, 1, kilo(llegada(PAPA, 999_999)))
        .await
        .json(201);
    assert_eq!(papa["stock"], HUNDIDO + 9_999_999 + 999_999);
    // Al pasar a unidad se pone en cero, sin contar.
    let papa = editar(&app, &token, PAPA, 500, "unidad").await;
    assert_eq!(
        (&papa["stock"], &papa["contado"]),
        (&json!(0), &json!(false))
    );
    // Las pesadas en camino ya no mueven nada.
    assert_eq!(hundir(3).await["stock"], 0);
    // De vuelta por kilo, sin contar y hundido otra vez: recibir lo deja en lo que llegó.
    editar(&app, &token, PAPA, 350, "kilo").await;
    assert_eq!(hundir(4).await["stock"], HUNDIDO);
    let papa = recibir(&app, &token, 2, kilo(llegada(PAPA, 500)))
        .await
        .json(201);
    assert_eq!(
        (&papa["stock"], &papa["contado"]),
        (&json!(500), &json!(true))
    );
}

/// Un modelo aparte de lo que debería pasar, contra 220 acciones al azar en dos productos que
/// cambian de forma sin parar: ventas de las dos formas, repetidas viejas, llegadas, compras, conteos
/// y costos escritos a mano. En cada paso se compara el stock, y al final, el costo de cada línea.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn de_ida_y_vuelta_entre_kilo_y_unidad_el_stock_es_el_del_modelo(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    #[derive(Clone, Copy, Debug)]
    struct Hoy {
        kilo: bool,
        stock: i64,
        contado: bool,
        precio: i64,
    }
    let prueba = Prueba::nueva(conexion);
    let (app, token) = con_mostrador(&prueba).await;
    let nuevo = |kilo, precio| Hoy {
        kilo,
        precio,
        stock: 0,
        contado: false,
    };
    let mut modelo = BTreeMap::from([(PAN, nuevo(false, 30)), (PAPA, nuevo(true, 350))]);
    let mut azar = Azar(2_026);
    let mut vendidas: Vec<(u32, Value, i64)> = Vec::new();
    let mut cambios_de_forma = 0;
    for vez in 1..=220 {
        let n = azar.uno_de(&[PAN, PAPA]);
        let mut hoy = modelo[&n];
        let forma = |kilo| if kilo { "kilo" } else { "unidad" };
        let cantidad = 1 + azar.hasta(3_000);
        match azar.hasta(12) {
            // Una venta de 1 a 5 líneas, sin mirar cómo se vende hoy cada uno.
            0..=4 => {
                let (mut lineas, mut suma) = (Vec::new(), 0);
                let (mut movido, mut sin_mover, mut otro_precio) = (false, false, false);
                for _ in 0..=azar.hasta(5) {
                    let n = azar.uno_de(&[PAN, PAPA]);
                    let cantidad = 1 + azar.hasta(3_000);
                    let suyo = modelo.get_mut(&n).unwrap();
                    let otro = 500 + azar.hasta(900);
                    let precio = azar.uno_de(&[suyo.precio, suyo.precio, otro]);
                    let (de_kilo, sale, linea) = match azar.hasta(4) {
                        0 => {
                            suma += cantidad * precio;
                            (false, cantidad, linea(n, cantidad, precio))
                        }
                        1 => {
                            let importe = dividido(i128::from(cantidad * precio), 1_000);
                            if importe == 0 {
                                continue;
                            }
                            suma += importe;
                            (true, cantidad, por_peso(n, cantidad, precio))
                        }
                        2 => {
                            let gramos = dividido(i128::from(cantidad * 1_000), precio.into());
                            suma += cantidad;
                            (true, gramos.max(1), por_monto(n, cantidad, precio))
                        }
                        _ => {
                            suma += cantidad;
                            lineas.push(otro_monto(cantidad));
                            continue;
                        }
                    };
                    if suyo.kilo == de_kilo {
                        suyo.stock -= sale;
                        movido = true;
                        otro_precio |= suyo.precio != precio;
                    } else {
                        sin_mover = true;
                    }
                    lineas.push(linea);
                }
                if lineas.is_empty() {
                    continue;
                }
                let cuerpo = venta(&lineas, yape(), suma);
                let guardada = vender(&app, &token, vez, cuerpo.clone()).await.json(201);
                assert_eq!(guardada["total"], suma, "{vez}");
                let mut lleva = Vec::new();
                if sin_mover {
                    lleva.push("forma_cambiada");
                }
                if movido && otro_precio {
                    lleva.push("precio_distinto");
                }
                let marcas = format!(
                    "SELECT ARRAY(SELECT unnest(marcas) ORDER BY 1)::text FROM ventas
                      WHERE id = '{}'",
                    venta_id(vez)
                );
                let marcas = prueba.filas(&marcas).await;
                assert_eq!(marcas, [format!("{{{}}}", lleva.join(","))], "{vez}");
                vendidas.push((vez, cuerpo, suma));
            }
            // Una vieja otra vez, de cuando nada era igual.
            5 if !vendidas.is_empty() => {
                let cual = azar.hasta(i64::try_from(vendidas.len()).unwrap());
                let (v, cuerpo, total) = &vendidas[usize::try_from(cual).unwrap()];
                let otra = vender(&app, &token, *v, cuerpo.clone()).await.json(200);
                assert_eq!(otra["total"], *total, "{vez}");
            }
            6 | 7 => {
                let llega = con(llegada(n, cantidad), "se_vende_por", forma(hoy.kilo));
                let pagado = Some(1 + azar.hasta(9_000));
                comprar(&app, &token, vez, compra(llega, pagado, None))
                    .await
                    .json(201);
                if !hoy.contado {
                    hoy.stock = hoy.stock.max(0);
                }
                hoy.stock += cantidad;
                hoy.contado = true;
                modelo.insert(n, hoy);
            }
            8 => {
                let motivo = hoy.contado.then_some("conteo");
                let cuenta = correccion(n, hoy.stock, cantidad, motivo);
                corregir(
                    &app,
                    &token,
                    vez,
                    con(cuenta, "se_vende_por", forma(hoy.kilo)),
                )
                .await
                .json(201);
                hoy.stock = cantidad;
                hoy.contado = true;
                modelo.insert(n, hoy);
            }
            // La otra forma, a veces con su costo escrito ahí mismo.
            _ => {
                cambios_de_forma += 1;
                // Desde 4 céntimos: con menos, 3 000 céntimos serían más de 999.999 kilos.
                let precio = 4 + azar.hasta(2_000);
                let visto = ahora(&app, &token, n).await;
                let datos = edicion(&visto, precio, forma(!hoy.kilo));
                let a_mano = Some(1 + azar.hasta(900));
                let costo = azar.uno_de(&[None, a_mano]);
                guardar_con_costo(&app, &token, n, datos, costo)
                    .await
                    .json(200);
                modelo.insert(n, nuevo(!hoy.kilo, precio));
            }
        }
        let lista = listar(&app, &token).await.json(200);
        for (n, hoy) in &modelo {
            let productos = lista["productos"].as_array().unwrap();
            let visto = productos.iter().find(|p| p["id"] == id(*n)).unwrap();
            assert_eq!(
                [&visto["stock"], &visto["contado"], &visto["precio"]],
                [&json!(hoy.stock), &json!(hoy.contado), &json!(hoy.precio)],
                "{vez}: el {n} debía estar {hoy:?}"
            );
        }
    }
    assert!(vendidas.len() > 60 && cambios_de_forma > 30);
    assert_eq!(costos_malos(&prueba).await, NADA);
    let de_cada_modo = "SELECT concat_ws('|', modo, count(costo) > 10)
                          FROM venta_lineas GROUP BY modo ORDER BY modo";
    assert_eq!(
        prueba.filas(de_cada_modo).await,
        ["monto|t", "otro|f", "peso|t", "unidad|t"]
    );
}

/// Dos bodegas con los mismos identificadores y las formas al revés venden a la vez, mientras sus
/// productos cambian de forma y de costo. Cada venta sale dos veces juntas, por servidores
/// distintos, y a veces la segunda dice lo mismo con otro modo: entra una, con el costo de su bodega
/// y de su forma.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn las_dos_formas_a_la_vez_en_dos_bodegas_iguales(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    async fn celular(servidores: [Router; 2], token: String, quien: u32) {
        let mut azar = Azar(u64::from(quien));
        for vez in 0..20 {
            let clave = quien * 100 + vez;
            let n = azar.uno_de(&[PAN, PAPA]);
            let app = &servidores[usize::from(azar.hasta(2) == 0)];
            if azar.hasta(4) == 0 {
                let hoy = ahora(app, &token, n).await;
                let forma = azar.uno_de(&["kilo", "unidad"]);
                let datos = edicion(&hoy, 350, forma);
                let costo = Some(1 + azar.hasta(5_000));
                let editado = guardar_con_costo(app, &token, n, datos, costo).await;
                assert!(matches!(editado.estado, 200 | 409), "{}", editado.texto);
                continue;
            }
            // «2 soles» y 571 g son los mismos números; 571 unidades, no.
            let de_todas = [
                por_monto(n, 200, 350),
                por_peso(n, 571, 350),
                linea(n, 571, 350),
                otro_monto(200),
            ];
            let armar = |primera: usize| {
                let lineas = [
                    de_todas[primera].clone(),
                    de_todas[(vez % 3) as usize].clone(),
                ];
                venta(&lineas, yape(), 1)
            };
            let una = armar(usize::try_from(azar.hasta(4)).unwrap());
            let mut otra = armar(usize::try_from(azar.hasta(4)).unwrap());
            otra["hora"] = una["hora"].clone();
            let igual = una["lineas"] == otra["lineas"];
            let (a, b) = tokio::join!(
                vender(&servidores[0], &token, clave, una),
                vender(&servidores[1], &token, clave, otra),
            );
            let segunda = if igual { 200 } else { 409 };
            assert_eq!(estados(&[a, b]), {
                let mut esperados = [201, segunda];
                esperados.sort_unstable();
                esperados
            });
        }
    }
    let prueba = Prueba::nueva(conexion);
    let (app, dueno) = con_mostrador(&prueba).await;
    let ajeno = otra_bodega(&prueba, ["kilo", "unidad"]).await;
    let servidores = [app, prueba.servidor(CLAVE)];
    let celulares: Vec<_> = (1..=6)
        .map(|quien| {
            let token = if quien % 2 == 0 { &dueno } else { &ajeno };
            tokio::spawn(celular(servidores.clone(), token.clone(), quien))
        })
        .collect();
    for celular in celulares {
        celular.await.unwrap();
    }
    assert_eq!(costos_malos(&prueba).await, NADA);
    // En las dos hay líneas que movieron stock y líneas que no.
    let vistos = "SELECT count(DISTINCT (bodega_id, movimiento_id IS NULL))::text
                    FROM venta_lineas WHERE modo <> 'otro'";
    assert_eq!(prueba.filas(vistos).await, ["4"]);
}

// --- Trampas al escribir ---

/// Campos repetidos, modos dobles y listas con algo de más. Si el servidor leyera uno y quien revisa
/// leyera el otro, se cobraría lo que nadie vio.
#[tokio::test]
async fn una_linea_con_dos_lecturas_no_se_entiende() {
    let app = sin_base();
    let papa = id(PAPA);
    let enviar_texto = async |lineas: String| {
        let cuerpo = format!(
            r#"{{"lineas":[{lineas}],"pago":{{"medio":"yape_plin"}},"total":200,"hora":1,"reloj":1}}"#
        );
        let pedido = Request::put(ruta_venta(1))
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(cuerpo))
            .unwrap();
        enviar(&app, pedido).await
    };
    // La misma línea bien escrita pasa a la siguiente revisión.
    let monto = format!(r#""producto_id":"{papa}","monto":200,"precio":350"#);
    let buena = enviar_texto(format!(r#"{{{monto},"modo":"monto"}}"#)).await;
    assert_eq!(buena.par(), SESION_CERRADA);
    for mala in [
        format!(r#"{{"modo":"monto","modo":"otro",{monto}}}"#),
        r#"{"modo":"otro","modo":"otro","monto":200}"#.to_owned(),
        format!(r#"{{"modo":"otro",{monto}}}"#),
        r#"{"modo":"otro","monto":200,"monto":1}"#.to_owned(),
        r#"{"modo":"otro","monto":200,"m\u006fnto":1}"#.to_owned(),
        format!(r#"{{"modo":"monto",{monto},"precio":1}}"#),
        format!(r#"{{"modo":"monto",{monto},"producto_id":"{}"}}"#, id(PAN)),
        format!(r#"{{"modo":"monto",{monto},"gramos":571}}"#),
        format!(r#"{{"modo":"monto",{monto},"gramos":null}}"#),
        format!(r#"["monto","{papa}",200,350,571]"#),
        format!(r#"["otro",200,"{papa}"]"#),
        r#"["otro"]"#.to_owned(),
        r#"{"otro":{"monto":200}}"#.to_owned(),
        r#"{"modo":{"otro":null},"monto":200}"#.to_owned(),
        r#"{"modo":3,"monto":200}"#.to_owned(),
        r#"{"modo":"otro","monto":2e2}"#.to_owned(),
        r#"{"modo":"otro","monto":[200]}"#.to_owned(),
        r#"{"modo":"otro ","monto":200}"#.to_owned(),
        r#"{"monto":200}"#.to_owned(),
        r#""otro""#.to_owned(),
        "null".to_owned(),
    ] {
        let respuesta = enviar_texto(mala.clone()).await;
        assert_eq!(respuesta.par(), PEDIDO_INVALIDO, "{mala}");
        let respuesta = enviar_texto(format!(r#"["otro",1],{mala}"#)).await;
        assert_eq!(respuesta.par(), PEDIDO_INVALIDO, "{mala}");
    }
}
