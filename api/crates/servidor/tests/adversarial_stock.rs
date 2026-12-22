//! Ataques al stock, los costos, las llegadas y las correcciones por las rutas (spec 005, tarea
//! A1).
//!
//! Escritas primero sin leer la implementación, solo con la spec, el contrato y `ATAQUES.md`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use axum::Router;
use axum::body::Body;
use axum::http::{Request, header};
use comun::*;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

const OTRA_BODEGA: &str = "0b0de6a0-0000-4000-8000-00000000000b";
const OTRO_CELULAR: &str = "900480318";
const VENDEDOR: &str = "900480319";
const OTRO_VENDEDOR: &str = "900480320";
const OTRO_DISPOSITIVO: &str = "d1590517-0000-4000-8000-000000000002";
const CODIGO: &str = "7750000000014";

fn pan() -> Value {
    datos(Some(CODIGO), "Pan francés", 30)
}

/// La app, el dueño y un vendedor, con el pan sin contar creado por la ruta.
async fn con_pan(prueba: &Prueba) -> (Router, String, String) {
    let (app, dueno) = tienda(prueba).await;
    prueba.vendedor(BODEGA, VENDEDOR).await;
    let vendedor = prueba.sesion(VENDEDOR, OTRO_DISPOSITIVO, 2).await;
    guardar(&app, &dueno, &id(1), pan()).await.json(201);
    (app, dueno, vendedor)
}

fn costo_en(respuesta: &Value) -> Option<(i64, i64)> {
    let costo = respuesta["costo"].as_object()?;
    Some((costo["pagado"].as_i64()?, costo["cantidad"].as_i64()?))
}

/// El stock y si está contado, como los ve cualquiera.
async fn stock_de(app: &Router, token: &str, n: u32) -> (i64, bool) {
    let lista = listar(app, token).await.json(200);
    let productos = lista["productos"].as_array().unwrap();
    let uno = productos.iter().find(|p| p["id"] == id(n)).unwrap();
    (
        uno["stock"].as_i64().unwrap(),
        uno["contado"].as_bool().unwrap(),
    )
}

// --- Lo que pasó de verdad ---

#[derive(Clone, Debug)]
enum Accion {
    Llegada {
        cantidad: i64,
        precio: Option<i64>,
        /// `None` por la ruta de todos.
        pagado: Option<Option<i64>>,
    },
    Conteo {
        hay: i64,
    },
    Edicion {
        costo: Option<i64>,
        costo_visto: Option<(i64, i64)>,
    },
}

#[derive(Clone, Debug)]
struct Hecho {
    ruta: String,
    cuerpo: Value,
    accion: Accion,
    estado: u16,
    respuesta: Value,
}

/// Cómo quedó el producto en una versión de la bodega.
#[derive(Clone, Debug, PartialEq)]
struct Estado {
    stock: i64,
    contado: bool,
    forma: String,
    precio: i64,
    edicion: i64,
}

/// Una unidad, o mil gramos.
fn uno(forma: &str) -> i64 {
    if forma == "kilo" { 1000 } else { 1 }
}

/// Lo que se muestra: el costo de uno, redondeado.
fn de_uno((pagado, cantidad): (i64, i64), forma: &str) -> i64 {
    (2 * uno(forma) * pagado + cantidad) / (2 * cantidad)
}

/// Los datos del producto que lleva una edición, por cualquiera de las dos rutas.
fn escrito_en(cuerpo: &Value) -> &Value {
    match &cuerpo["datos"] {
        Value::Null => cuerpo,
        datos => datos,
    }
}

impl Hecho {
    /// El costo que dejó esta edición, si la respuesta lo muestra y no era ya el que se veía.
    fn costo_dejado(&self) -> Option<(i64, i64)> {
        let Accion::Edicion { costo, costo_visto } = self.accion else {
            return None;
        };
        let forma = escrito_en(&self.cuerpo)["se_vende_por"].as_str()?;
        let dejado = (costo?, uno(forma));
        let igual = costo_visto.is_some_and(|visto| de_uno(visto, forma) == dejado.0);
        (costo_en(&self.respuesta) == Some(dejado) && !igual).then_some(dejado)
    }
}

fn estado_en(producto: &Value) -> (i64, Estado) {
    (
        producto["version"].as_i64().unwrap(),
        Estado {
            stock: producto["stock"].as_i64().unwrap(),
            contado: producto["contado"].as_bool().unwrap(),
            forma: producto["se_vende_por"].as_str().unwrap().to_owned(),
            precio: producto["precio"].as_i64().unwrap(),
            edicion: producto["edicion"].as_i64().unwrap(),
        },
    )
}

/// El producto de una respuesta de cualquier ruta.
fn producto_en(respuesta: &Value) -> &Value {
    match &respuesta["producto"] {
        Value::Null => respuesta,
        producto => producto,
    }
}

/// Cuatro celulares reciben, compran, cuentan, cambian la forma, el precio y el costo, y repiten
/// pedidos propios y ajenos, todo a la vez, mientras otros dos leen. Después se rehace la historia
/// con lo que se pidió y lo que se respondió, sin mirar la base: cada versión tiene un solo
/// estado, cada estado sale del anterior y de un solo pedido. Cambiar solo el costo gasta un número
/// de la bodega y no toca el producto: dentro de una versión, cada costo sale del que veía quien lo
/// escribió, y el que se responde es uno de esos.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn lo_que_se_responde_cuenta_una_sola_historia(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, vendedor) = con_pan(&prueba).await;
    let hechos = Arc::new(std::sync::Mutex::new(Vec::<Hecho>::new()));
    let sigue = Arc::new(AtomicBool::new(true));
    // La primera versión, antes de que nadie la cambie.
    let al_empezar = ver_con_costo(&app, &dueno, 1).await.json(200);

    let mut celulares = Vec::new();
    for quien in 0..4u32 {
        let (app, hechos) = (app.clone(), Arc::clone(&hechos));
        let token = if quien == 3 { &vendedor } else { &dueno }.clone();
        let es_dueno = quien != 3;
        celulares.push(tokio::spawn(async move {
            let mut azar = 0x9E37_79B9_u32.wrapping_mul(quien + 1) | 1;
            let mut dado = move |caras: u32| {
                azar ^= azar << 13;
                azar ^= azar >> 17;
                azar ^= azar << 5;
                azar % caras
            };
            let lista = listar(&app, &token).await.json(200);
            let (_, mut visto) = estado_en(&lista["productos"][0]);
            for paso in 0..40u32 {
                let numero = 100 * (quien + 1) + paso;
                let suerte = dado(10);
                let nuevo = if suerte < 4 {
                    let precio = (dado(4) == 0).then(|| i64::from(30 + dado(3)));
                    let cantidad = i64::from(1 + dado(9));
                    let mut cuerpo = con(llegada(1, cantidad), "se_vende_por", visto.forma.clone());
                    if let Some(precio) = precio {
                        cuerpo["precio"] = precio.into();
                    }
                    // Lo pagado no se repite, y nunca sale igual a un costo escrito a mano.
                    let pagado = (es_dueno && dado(3) > 0)
                        .then(|| (dado(3) > 0).then(|| i64::from(10_000 + numero)));
                    let accion = Accion::Llegada {
                        cantidad,
                        precio,
                        pagado,
                    };
                    match pagado {
                        None => (ruta_llegada(numero), cuerpo, accion),
                        Some(p) => (ruta_compra(numero), compra(cuerpo, p, None), accion),
                    }
                } else if suerte < 7 {
                    let hay = i64::from(dado(60));
                    let motivo = (dado(4) > 0).then_some("conteo");
                    let cuerpo = con(
                        correccion(1, visto.stock, hay, motivo),
                        "se_vende_por",
                        visto.forma.clone(),
                    );
                    (ruta_correccion(numero), cuerpo, Accion::Conteo { hay })
                } else if suerte < 9 {
                    let mut forma = if dado(3) == 0 { "kilo" } else { "unidad" }.to_owned();
                    let mut precio = i64::from(30 + dado(3));
                    let (mut costo, mut costo_visto) = (None, None);
                    if es_dueno && dado(3) > 0 {
                        // Como la app: mira el costo antes de escribir otro.
                        let r = ver_con_costo(&app, &token, 1).await.json(200);
                        visto = estado_en(producto_en(&r)).1;
                        costo_visto = costo_en(&r);
                        if dado(4) > 0 {
                            (forma, precio) = (visto.forma.clone(), visto.precio);
                        }
                        // Uno propio de este pedido o, a veces, el mismo que se muestra.
                        let mostrado = costo_visto
                            .map(|c| de_uno(c, &visto.forma))
                            .filter(|c| *c <= 9_999_999);
                        let igual = dado(5) == 0 && forma == visto.forma;
                        costo = mostrado.filter(|_| igual).or(Some(i64::from(numero)));
                    }
                    let mut cuerpo = con(pan(), "se_vende_por", forma);
                    cuerpo["precio"] = precio.into();
                    cuerpo["edicion"] = visto.edicion.into();
                    let accion = Accion::Edicion { costo, costo_visto };
                    if es_dueno {
                        let costo_visto = costo_visto.map(
                            |(pagado, cantidad)| json!({ "pagado": pagado, "cantidad": cantidad }),
                        );
                        let cuerpo =
                            json!({ "datos": cuerpo, "costo": costo, "costo_visto": costo_visto });
                        (ruta_dueno(1), cuerpo, accion)
                    } else {
                        (format!("/v1/productos/{}", id(1)), cuerpo, accion)
                    }
                } else {
                    // Otra vez uno ya enviado, quizá por otro celular.
                    let previos = hechos.lock().unwrap().clone();
                    let Some(previo) = previos.get(dado(1000) as usize % previos.len().max(1))
                    else {
                        continue;
                    };
                    (
                        previo.ruta.clone(),
                        previo.cuerpo.clone(),
                        previo.accion.clone(),
                    )
                };
                let (ruta, cuerpo, accion) = nuevo;
                let respuesta = poner(&app, &token, &ruta, cuerpo.clone()).await;
                assert!(
                    [200, 201, 403, 409].contains(&respuesta.estado),
                    "{ruta} {cuerpo}: {} {}",
                    respuesta.estado,
                    respuesta.texto
                );
                let respuesta_json = respuesta.json(respuesta.estado);
                if respuesta.estado != 403 {
                    visto = estado_en(producto_en(&respuesta_json)).1;
                }
                hechos.lock().unwrap().push(Hecho {
                    ruta,
                    cuerpo,
                    accion,
                    estado: respuesta.estado,
                    respuesta: respuesta_json,
                });
            }
        }));
    }
    let mut lectores = Vec::new();
    for detalle in [true, false] {
        let (app, dueno, sigue) = (app.clone(), dueno.clone(), Arc::clone(&sigue));
        lectores.push(tokio::spawn(async move {
            let mut leido = Vec::new();
            while sigue.load(Ordering::Relaxed) {
                leido.push(if detalle {
                    ver_con_costo(&app, &dueno, 1).await.json(200)
                } else {
                    listar(&app, &dueno).await.json(200)["productos"][0].clone()
                });
            }
            leido
        }));
    }
    for celular in celulares {
        celular.await.unwrap();
    }
    sigue.store(false, Ordering::Relaxed);
    let mut leido = vec![al_empezar];
    for lector in lectores {
        leido.extend(lector.await.unwrap());
    }
    leido.push(ver_con_costo(&app, &dueno, 1).await.json(200));
    let hechos = Arc::try_unwrap(hechos).unwrap().into_inner().unwrap();

    // Cada versión, un solo estado.
    let mut estados: BTreeMap<i64, Estado> = BTreeMap::new();
    let respuestas = hechos.iter().filter(|h| h.estado != 403);
    for respuesta in respuestas.map(|h| &h.respuesta).chain(&leido) {
        let (version, estado) = estado_en(producto_en(respuesta));
        let otro = estados.entry(version).or_insert_with(|| estado.clone());
        assert_eq!(*otro, estado, "dos estados en la versión {version}");
    }

    // Cada 201, una versión propia, y cada identificador, un solo 201.
    let mut autores: BTreeMap<i64, &Hecho> = BTreeMap::new();
    let mut guardados = BTreeMap::new();
    for hecho in hechos.iter().filter(|h| h.estado == 201) {
        let (version, _) = estado_en(producto_en(&hecho.respuesta));
        assert!(autores.insert(version, hecho).is_none(), "{hecho:?}");
        let antes = guardados.insert(hecho.ruta.clone(), version);
        assert_eq!(antes, None, "dos veces 201 en {}", hecho.ruta);
    }
    // Las versiones que faltan son de una edición que subió `edicion`: la 200 que la muestra. Si
    // otra pidió lo mismo a la vez, es la que además dejó su costo.
    let ediciones = || {
        let editan = |h: &&Hecho| h.estado == 200 && matches!(h.accion, Accion::Edicion { .. });
        hechos.iter().filter(editan)
    };
    for hecho in ediciones() {
        let (version, estado) = estado_en(producto_en(&hecho.respuesta));
        if escrito_en(&hecho.cuerpo)["edicion"] == estado.edicion - 1 {
            let autor = autores.entry(version).or_insert(hecho);
            if autor.estado == 200 && hecho.costo_dejado().is_some() {
                *autor = hecho;
            }
        }
    }
    // Las que solo cambiaron el costo: `edicion` quedó igual. Repetidas se ven en versiones
    // posteriores; vale la primera.
    let mut solo_costo: BTreeMap<String, (i64, &Hecho)> = BTreeMap::new();
    for hecho in ediciones() {
        let (version, estado) = estado_en(producto_en(&hecho.respuesta));
        let misma = escrito_en(&hecho.cuerpo)["edicion"] == estado.edicion;
        if misma && hecho.costo_dejado().is_some() {
            let clave = hecho.cuerpo.to_string();
            let primera = solo_costo.entry(clave).or_insert((version, hecho));
            if version < primera.0 {
                *primera = (version, hecho);
            }
        }
    }
    let sin_version = solo_costo.len();
    assert!(sin_version > 0, "nadie cambió solo el costo");

    let mut costos: BTreeMap<String, (i64, i64)> = BTreeMap::new();
    let mut costos_en_version: BTreeMap<i64, Vec<Option<(i64, i64)>>> = BTreeMap::new();
    let versiones: Vec<i64> = estados.keys().copied().collect();
    assert_eq!(versiones[0], 1);
    assert!(
        versiones.len() > 60,
        "casi nada se guardó: {}",
        versiones.len()
    );
    // Dentro de una versión: del costo con que empieza, a cada uno escrito viendo el anterior.
    let mut cadena = |version: i64, forma: &str, costos: &mut BTreeMap<String, (i64, i64)>| {
        let mut vistos = vec![costos.get(forma).copied()];
        while let Some(clave) = solo_costo.iter().find_map(|(clave, (en, hecho))| {
            let Accion::Edicion { costo_visto, .. } = hecho.accion else {
                return None;
            };
            let sigue = *en == version && costo_visto == *vistos.last().unwrap();
            sigue.then(|| clave.clone())
        }) {
            let (_, hecho) = solo_costo.remove(&clave).unwrap();
            let dejado = hecho.costo_dejado().unwrap();
            costos.insert(forma.to_owned(), dejado);
            vistos.push(Some(dejado));
        }
        costos_en_version.insert(version, vistos);
    };
    cadena(1, &estados[&1].forma, &mut costos);
    for par in versiones.windows(2) {
        let (anterior, version) = (par[0], par[1]);
        let antes = &estados[&anterior];
        let ahora = &estados[&version];
        let hecho = autores
            .get(&version)
            .unwrap_or_else(|| panic!("nadie hizo la versión {version}"));
        let mut debe = antes.clone();
        match hecho.accion {
            Accion::Llegada {
                cantidad,
                precio,
                pagado,
            } => {
                debe.stock += cantidad;
                debe.contado = true;
                if let Some(precio) = precio.filter(|p| *p != antes.precio) {
                    debe.precio = precio;
                    debe.edicion += 1;
                }
                if let Some(pagado) = pagado.flatten() {
                    costos.insert(antes.forma.clone(), (pagado, cantidad));
                }
            }
            Accion::Conteo { hay } => {
                debe.stock = hay;
                debe.contado = true;
            }
            Accion::Edicion { costo, costo_visto } => {
                let escrito = escrito_en(&hecho.cuerpo);
                let forma = escrito["se_vende_por"].as_str().unwrap();
                if forma != antes.forma {
                    debe.forma = forma.to_owned();
                    debe.stock = 0;
                    debe.contado = false;
                }
                debe.precio = escrito["precio"].as_i64().unwrap();
                debe.edicion += 1;
                if let Some(costo) = costo {
                    let vale = costos.get(forma).copied();
                    if vale.map(|vale| de_uno(vale, forma)) != Some(costo) {
                        if forma == antes.forma {
                            assert_eq!(costo_visto, vale, "pisó uno que no vio: {hecho:?}");
                        }
                        costos.insert(forma.to_owned(), (costo, uno(forma)));
                    }
                }
            }
        }
        assert_eq!(*ahora, debe, "versión {version}, tras {antes:?}: {hecho:?}");
        cadena(version, &debe.forma, &mut costos);
    }
    assert!(
        solo_costo.is_empty(),
        "pisaron un costo que no veían: {solo_costo:?}"
    );
    // Los números que faltan son los de esos cambios de costo, y ninguno más: nada se guardó sin
    // que alguien lo viera.
    let (_, queda) = estado_en(producto_en(leido.last().unwrap()));
    let una = con(llegada(1, 1), "se_vende_por", queda.forma);
    let siguiente = recibir(&app, &dueno, 9_000, una).await.json(201);
    let (siguiente, _) = estado_en(&siguiente);
    let faltan = usize::try_from(siguiente).unwrap() - 1 - versiones.len();
    assert_eq!(
        faltan, sin_version,
        "números gastados sin un cambio a la vista"
    );
    // El costo de cada respuesta es uno de los de esa versión.
    let respuestas = hechos.iter().map(|h| &h.respuesta).chain(&leido);
    let mut con_costo = 0;
    for respuesta in respuestas.filter(|r| r.get("costo").is_some()) {
        let (version, _) = estado_en(producto_en(respuesta));
        assert!(
            costos_en_version[&version].contains(&costo_en(respuesta)),
            "costo en la versión {version}: {respuesta} y no {:?}",
            costos_en_version[&version]
        );
        con_costo += 1;
    }
    assert!(con_costo > 50, "solo se vieron {con_costo} costos");
}

// --- Un identificador para todo ---

/// El mismo identificador como producto, llegada y corrección. Que el libro ya tenga ese número no
/// hace pasar por «lo que se puso al crear» algo que entró después.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn un_mismo_identificador_para_todo(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, vendedor) = con_pan(&prueba).await;
    let de = |n: u32| datos(None, &format!("Producto {n}"), 100);
    let en = |clase: &str, n: u32| format!("/v1/{clase}/{}", id(n));

    // Creado sin contar; después llegan 5, o se cuentan 5, con el número del producto.
    for (n, clase, cuerpo) in [
        (5, "llegadas", llegada(5, 5)),
        (6, "correcciones", correccion(6, 0, 5, None)),
        (7, "correcciones", correccion(7, 0, 5, Some("conteo"))),
    ] {
        guardar(&app, &dueno, &id(n), de(n)).await.json(201);
        let ruta = en(clase, n);
        poner(&app, &dueno, &ruta, cuerpo.clone()).await.json(201);
        let foto = prueba.foto(None).await;
        // La creación, repetida tal cual, sigue siendo la misma.
        guardar(&app, &dueno, &id(n), de(n)).await.json(200);
        // Con un stock que nadie puso al crear, no.
        for stock in [0, 5] {
            let r = guardar(&app, &dueno, &id(n), con(de(n), "stock", stock)).await;
            assert_eq!(r.json(409)["codigo"], "producto_cambiado", "{n} {stock}");
        }
        poner(&app, &vendedor, &ruta, cuerpo).await.json(200);
        assert_eq!(prueba.foto(None).await, foto, "{n}");
    }

    // Creado con 60: ese número ya está gastado, y nada lo hace pasar por otra cosa.
    guardar(&app, &dueno, &id(8), con(de(8), "stock", 60))
        .await
        .json(201);
    let foto = prueba.foto(None).await;
    for (clase, cuerpo) in [
        ("llegadas", llegada(8, 60)),
        ("dueno/llegadas", compra(llegada(8, 60), Some(100), None)),
        ("correcciones", correccion(8, 0, 60, None)),
        ("correcciones", correccion(8, 0, 60, Some("conteo"))),
        ("correcciones", correccion(8, 60, 60, Some("mal_anotado"))),
    ] {
        let r = poner(&app, &dueno, &en(clase, 8), cuerpo).await.json(409);
        assert_eq!(r["codigo"], "ya_guardado", "{clase}");
        assert_eq!(r["producto"]["stock"], 60);
    }
    assert_eq!(prueba.foto(None).await, foto);

    // Los tres a la vez, con un número nuevo: entra uno.
    let n = 9;
    let envios = vec![
        (dueno.as_str(), en("llegadas", n), llegada(1, 4)),
        (
            dueno.as_str(),
            en("dueno/llegadas", n),
            compra(llegada(1, 4), Some(100), None),
        ),
        (
            vendedor.as_str(),
            en("correcciones", n),
            correccion(1, 0, 4, None),
        ),
        (
            dueno.as_str(),
            en("dueno/llegadas", n),
            compra(llegada(1, 4), Some(200), None),
        ),
    ];
    let respuestas = poner_a_la_vez(&prueba, &app, envios).await;
    assert_eq!(estados(&respuestas), [201, 409, 409, 409]);
    assert_eq!(stock_de(&app, &dueno, 1).await, (4, true));
}

/// Los mismos identificadores de llegada, corrección y producto en dos bodegas: cada una guarda lo
/// suyo, y nada de la respuesta dice que en la otra ya existían.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn los_identificadores_de_otra_bodega_no_estorban_ni_delatan(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, _) = con_pan(&prueba).await;
    prueba.cuenta(OTRA_BODEGA, OTRO_CELULAR).await;
    let ajeno = prueba.sesion(OTRO_CELULAR, DISPOSITIVO, 3).await;
    let pagado = |n: u32, cantidad: i64, monto: i64, a: &str| {
        compra(llegada(n, cantidad), Some(monto), Some(a))
    };
    comprar(&app, &dueno, 1, pagado(1, 50, 1000, "Proveedor de A"))
        .await
        .json(201);
    corregir(&app, &dueno, 1, correccion(1, 50, 40, Some("conteo")))
        .await
        .json(201);
    let de_a = prueba.foto(Some(BODEGA)).await;

    // B apunta al producto de A con lo que A ya usó, y con algo que no existe en ninguna.
    let intentos = |l: u32, n: u32| {
        [
            (ruta_llegada(l), llegada(n, 50)),
            (ruta_compra(l), pagado(n, 50, 1000, "Proveedor de A")),
            (ruta_correccion(l), correccion(n, 50, 40, Some("conteo"))),
            (
                ruta_dueno(n),
                json!({ "datos": con(pan(), "edicion", 1), "costo": 20 }),
            ),
        ]
    };
    let mut de_b = prueba.foto(Some(OTRA_BODEGA)).await;
    for ((ruta, cuerpo), (otra, nadie)) in intentos(1, 1).into_iter().zip(intentos(77, 77)) {
        let r = poner(&app, &ajeno, &ruta, cuerpo).await;
        assert_eq!(r.par(), PRODUCTO_NO_EXISTE, "{ruta}");
        let r = poner(&app, &ajeno, &otra, nadie).await;
        assert_eq!(r.par(), PRODUCTO_NO_EXISTE, "{otra}");
    }
    assert_eq!(prueba.foto(Some(OTRA_BODEGA)).await, de_b);

    // Con su propio producto, del mismo número, B guarda lo suyo con los mismos identificadores.
    guardar(&app, &ajeno, &id(1), pan()).await.json(201);
    let r = comprar(&app, &ajeno, 1, pagado(1, 7, 70, "Proveedor de B"))
        .await
        .json(201);
    assert_eq!(costo_en(&r), Some((70, 7)));
    corregir(&app, &ajeno, 1, correccion(1, 7, 6, Some("conteo")))
        .await
        .json(201);
    assert_eq!(stock_de(&app, &ajeno, 1).await, (6, true));
    // Gastado en B y apuntando a uno que solo tiene A: tampoco existe.
    guardar(&app, &dueno, &id(2), datos(None, "Solo de A", 100))
        .await
        .json(201);
    de_b = prueba.foto(Some(OTRA_BODEGA)).await;
    let r = recibir(&app, &ajeno, 1, llegada(2, 7)).await;
    assert_eq!(r.par(), PRODUCTO_NO_EXISTE);
    assert_eq!(prueba.foto(Some(OTRA_BODEGA)).await, de_b);
    let ahora = prueba.foto(Some(BODEGA)).await;
    let cambiadas: Vec<_> = de_a.iter().filter(|fila| !ahora.contains(fila)).collect();
    assert_eq!(cambiadas.len(), 1, "solo su versión: {cambiadas:?}");
}

// --- Mala señal ---

/// Cada pedido se corta en un momento distinto y se repite. Entra una vez, con su costo y su
/// compra, y la conexión cortada no queda con nada de la bodega anterior.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn un_pedido_cortado_y_repetido_entra_una_vez(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, _) = con_pan(&prueba).await;
    prueba.cuenta(OTRA_BODEGA, OTRO_CELULAR).await;
    let ajeno = prueba.sesion(OTRO_CELULAR, DISPOSITIVO, 3).await;
    const CUANTOS: u32 = 30;
    let mut ya_estaban = 0;
    for n in 0..CUANTOS {
        let cuerpo = compra(llegada(1, 3), Some(i64::from(100 + n)), Some("Proveedor"));
        let pedido = tokio::spawn({
            let (app, dueno, cuerpo) = (app.clone(), dueno.clone(), cuerpo.clone());
            async move { comprar(&app, &dueno, n, cuerpo).await }
        });
        tokio::time::sleep(Duration::from_micros(u64::from(n) * 400)).await;
        pedido.abort();
        let vacia = listar(&app, &ajeno).await;
        assert_eq!(vacia.par(), SIN_PRODUCTOS);
        let r = comprar(&app, &dueno, n, cuerpo).await;
        assert!([200, 201].contains(&r.estado), "{n}: {}", r.texto);
        ya_estaban += u32::from(r.estado == 200);
        assert_eq!(
            costo_en(&r.json(r.estado)),
            Some((i64::from(100 + n), 3)),
            "{n}"
        );
    }
    assert!(ya_estaban < CUANTOS, "ningún corte llegó a tiempo");
    assert_eq!(
        stock_de(&app, &dueno, 1).await,
        (3 * i64::from(CUANTOS), true)
    );
    let cuantos = CUANTOS as usize;
    assert_eq!(prueba.libro().await.len(), cuantos);
    assert_eq!(prueba.costos().await.len(), cuantos);
    assert_eq!(prueba.compras().await.len(), cuantos);
}

// --- El costo que vale ---

/// El dueño escribe un costo mirando S/ 3.80; antes de que guarde, su esposa anota una compra que
/// lo deja en S/ 4.20. Lo que se movió no es solo el stock: CA-7 pide 409.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn un_costo_escrito_antes_de_una_compra_no_la_pisa(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, _) = con_pan(&prueba).await;
    let r = guardar_con_costo(&app, &dueno, 1, con(pan(), "edicion", 1), Some(380)).await;
    let r = r.json(200);
    assert_eq!(costo_en(&r), Some((380, 1)));
    let editado = con(pan(), "edicion", r["producto"]["edicion"].clone());

    comprar(&app, &dueno, 1, compra(llegada(1, 10), Some(4200), None))
        .await
        .json(201);
    // Todo lo demás está al día: lo único viejo es el costo que veía.
    let r = cambiar_costo(&app, &dueno, 1, editado, 390, Some((380, 1))).await;
    assert_eq!(
        (
            r.estado,
            costo_en(&ver_con_costo(&app, &dueno, 1).await.json(200))
        ),
        (409, Some((4200, 10))),
        "{}",
        r.texto
    );
}

/// Ningún céntimo se pierde ni se inventa: divisiones que no salen, el costo mostrado que vuelve,
/// ida y vuelta de forma, lo que cuesta menos de un céntimo y lo que pasa de cualquier tope.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn el_costo_exacto_sobrevive(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, vendedor) = con_pan(&prueba).await;
    let mut edicion = 1;
    let mut l = 0;
    // `(pagado, llegó, por kilo, el mostrado)`.
    for (pagado, llego, kilo, visto) in [
        (1000, 3, false, 333),
        (5, 10, false, 1),
        (30, 100, false, 0),
        (1, 9_999, false, 0),
        (9_999_999, 1, false, 9_999_999),
        (9_999_999, 7, false, 1_428_571),
        (169, 677, true, 250),
        (9_999_999, 1, true, 9_999_999_000),
        (1, 999_999, true, 0),
    ] {
        let forma = if kilo { "kilo" } else { "unidad" };
        let escribir = |forma: &str, precio: i64, edicion: i32| {
            let cuerpo = con(con(pan(), "se_vende_por", forma), "edicion", edicion);
            con(cuerpo, "precio", precio)
        };
        // Un vendedor lo deja en esta forma y con otro precio.
        let r = guardar(
            &app,
            &vendedor,
            &id(1),
            escribir(forma, 40 + i64::from(edicion), edicion),
        )
        .await;
        edicion = i32::try_from(r.json(200)["edicion"].as_i64().unwrap()).unwrap();
        l += 1;
        let cuerpo = compra(
            con(llegada(1, llego), "se_vende_por", forma),
            Some(pagado),
            None,
        );
        let r = comprar(&app, &dueno, l, cuerpo).await.json(201);
        let exacto = Some((pagado, llego));
        assert_eq!(costo_en(&r), exacto);
        let filas = prueba.costos().await.len();

        // Vuelve el que se ve, con otro precio: vale como no tocado. Fuera de los topes, se
        // rechaza y tampoco cambia nada.
        let vuelve = escribir(forma, 90, edicion);
        let r = guardar_con_costo(&app, &dueno, 1, vuelve, Some(visto)).await;
        if (1..=9_999_999).contains(&visto) {
            assert_eq!(costo_en(&r.json(200)), exacto, "{pagado} entre {llego}");
            edicion += 1;
        } else {
            assert_eq!(r.par(), COSTO_INVALIDO, "{pagado} entre {llego}");
        }

        // Ida y vuelta de forma, dos veces, también con el mostrado al volver.
        let otra = if kilo { "unidad" } else { "kilo" };
        for costo in [None, (1..=9_999_999).contains(&visto).then_some(visto)] {
            let r = guardar_con_costo(&app, &dueno, 1, escribir(otra, 90, edicion), None).await;
            r.json(200);
            let r = guardar_con_costo(&app, &dueno, 1, escribir(forma, 90, edicion + 1), costo);
            assert_eq!(costo_en(&r.await.json(200)), exacto);
            edicion += 2;
        }
        assert_eq!(stock_de(&app, &dueno, 1).await, (0, false));
        assert_eq!(prueba.costos().await.len(), filas, "{pagado} entre {llego}");
    }
}

// --- Lo que averigua un vendedor ---

/// Dos bodegas iguales, salvo que en una el dueño escribió costos, pagos y proveedor, y en la otra
/// nada. Un vendedor de cada una hace lo mismo: todas las respuestas son idénticas.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn el_vendedor_ve_lo_mismo_haya_costos_o_no(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let mut vendedores = Vec::new();
    let app = prueba.servidor(CLAVE);
    for (n, bodega, celular, del_vendedor, sabe) in [
        (1, BODEGA, CELULAR, VENDEDOR, true),
        (2, OTRA_BODEGA, OTRO_CELULAR, OTRO_VENDEDOR, false),
    ] {
        prueba.cuenta(bodega, celular).await;
        prueba.vendedor(bodega, del_vendedor).await;
        let dueno = prueba.sesion(celular, DISPOSITIVO, n).await;
        vendedores.push(prueba.sesion(del_vendedor, OTRO_DISPOSITIVO, n + 10).await);
        let si = |monto: i64| sabe.then_some(monto);
        let nuevo = con(pan(), "stock", 60);
        guardar_con_costo(&app, &dueno, 1, nuevo, si(20))
            .await
            .json(201);
        let a = sabe.then_some("Distribuidora de ejemplo");
        comprar(&app, &dueno, 1, compra(llegada(1, 10), si(420), a))
            .await
            .json(201);
        // Perdiendo dinero, y con la llegada anotada dos veces.
        let caro = compra(con(llegada(1, 1), "precio", 35), si(9_999_999), a);
        for estado in [201, 200] {
            comprar(&app, &dueno, 2, caro.clone()).await.json(estado);
        }
    }
    let editado = |edicion: i32, forma: &str| {
        con(
            con(con(pan(), "edicion", edicion), "se_vende_por", forma),
            "precio",
            35,
        )
    };
    let producto = format!("/v1/productos/{}", id(1));
    let mut pasos: Vec<(&str, String, Option<Value>)> = vec![
        ("GET", "/v1/productos".into(), None),
        ("GET", "/v1/productos?desde=2".into(), None),
        ("GET", ruta_dueno(1), None),
        ("GET", ruta_dueno(9), None),
        // La creación del dueño, repetida.
        ("PUT", producto.clone(), Some(con(pan(), "stock", 60))),
        (
            "PUT",
            producto.clone(),
            Some(con(editado(1, "unidad"), "costo", 20)),
        ),
        ("PUT", producto.clone(), Some(editado(1, "kilo"))),
    ];
    for costo in [20, 42, 9_999_999] {
        let cuerpo = json!({ "datos": editado(2, "unidad"), "costo": costo });
        pasos.push(("PUT", ruta_dueno(1), Some(cuerpo)));
        let cuerpo = compra(llegada(1, 10), Some(costo), None);
        pasos.push(("PUT", ruta_compra(1), Some(cuerpo)));
    }
    for (l, cantidad) in [(1, 10), (1, 11), (2, 1), (3, 5), (3, 5)] {
        pasos.push(("PUT", ruta_llegada(l), Some(llegada(1, cantidad))));
    }
    pasos.extend([
        ("PUT", ruta_correccion(2), Some(correccion(1, 71, 70, None))),
        (
            "PUT",
            ruta_correccion(2),
            Some(correccion(1, 76, 70, Some("conteo"))),
        ),
        ("PUT", producto.clone(), Some(editado(2, "kilo"))),
        ("PUT", producto.clone(), Some(editado(3, "unidad"))),
        ("GET", "/v1/productos".into(), None),
    ]);
    let mut vistos = std::collections::BTreeSet::new();
    for (metodo, ruta, cuerpo) in pasos {
        let mut par = Vec::new();
        for token in &vendedores {
            let r = pedir(&app, metodo, &ruta, Some(token), cuerpo.clone()).await;
            assert!(!r.texto.contains("Distribuidora"), "{ruta}: {}", r.texto);
            vistos.insert(r.estado);
            par.push((r.estado, r.texto));
        }
        assert_eq!(par[0], par[1], "{metodo} {ruta} {cuerpo:?}");
    }
    assert_eq!(Vec::from_iter(vistos), [200, 201, 400, 403, 409]);
}

/// Un dueño que pasa a vendedor con la sesión abierta deja de ver costos en el siguiente pedido, y
/// lo que repite no se los devuelve. Retirado, tampoco, aunque el pedido ya estuviera esperando.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn quien_deja_de_ser_dueno_deja_de_ver_costos(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, _) = con_pan(&prueba).await;
    let escrito = compra(llegada(1, 10), Some(420), Some("Proveedor"));
    comprar(&app, &dueno, 1, escrito.clone()).await.json(201);
    let costo = json!({ "datos": con(pan(), "edicion", 1), "costo": 50 });

    // El cambio de rol entra mientras una compra espera el candado de la bodega.
    let mut candado = desde_fuera(&prueba).await;
    sqlx::raw_sql("SELECT id FROM bodegas FOR UPDATE")
        .execute(&mut *candado)
        .await
        .unwrap();
    let en_espera = vec![tokio::spawn({
        let (app, dueno) = (app.clone(), dueno.clone());
        async move { comprar(&app, &dueno, 2, compra(llegada(1, 1), Some(7), None)).await }
    })];
    assert!(detenidos(&prueba, 1, &en_espera).await);
    prueba
        .sql(&format!(
            "UPDATE usuarios SET rol = 'vendedor' WHERE celular = '{CELULAR}'"
        ))
        .await;
    candado.rollback().await.unwrap();
    for pedido in en_espera {
        let r = pedido.await.unwrap();
        // Se le preguntó el rol al llegar: hoy entra. Que después lo rechace tampoco está mal.
        assert!([201, 403].contains(&r.estado), "{}", r.texto);
    }

    let foto = prueba.foto(None).await;
    for (metodo, ruta, cuerpo) in [
        ("GET", ruta_dueno(1), None),
        ("PUT", ruta_dueno(1), Some(costo)),
        ("PUT", ruta_compra(1), Some(escrito)),
    ] {
        let r = pedir(&app, metodo, &ruta, Some(&dueno), cuerpo).await;
        assert_eq!(r.par(), SOLO_DUENO, "{metodo} {ruta}");
    }
    let sin_sesiones = |foto: Vec<String>| -> Vec<String> {
        foto.into_iter()
            .filter(|fila| !fila.starts_with("sesiones"))
            .collect()
    };
    assert_eq!(sin_sesiones(prueba.foto(None).await), sin_sesiones(foto));
    // Sigue pudiendo recibir, sin costo a la vista.
    let r = recibir(&app, &dueno, 3, llegada(1, 1)).await.json(201);
    assert!(r.get("costo").is_none());
}

// --- Números y textos ---

/// JSON con trampa y números en el borde: siempre 4xx, nunca 503, y nada cambia.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn numeros_y_json_con_trampa(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, _) = con_pan(&prueba).await;
    corregir(&app, &dueno, 1, correccion(1, 0, 10, None))
        .await
        .json(201);
    corregir(&app, &dueno, 2, correccion(1, 10, 4, Some("conteo")))
        .await
        .json(201);
    let foto = prueba.foto(None).await;
    let crudo = async |ruta: String, cuerpo: String| {
        let pedido = Request::put(ruta)
            .header(header::AUTHORIZATION, format!("Bearer {dueno}"))
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(cuerpo))
            .unwrap();
        enviar(&app, pedido).await
    };
    let uno = id(1);
    // La misma clave dos veces: no vale ni la primera ni la segunda.
    let base = format!(r#""producto_id":"{uno}","se_vende_por":"unidad""#);
    for (ruta, cuerpo) in [
        (
            ruta_llegada(1),
            format!(r#"{{{base},"cantidad":1,"cantidad":9999}}"#),
        ),
        (
            ruta_compra(1),
            format!(r#"{{"llegada":{{{base},"cantidad":1}},"pagado":1,"pagado":null}}"#),
        ),
        (ruta_llegada(1), format!(r#"{{{base},"cantidad":1.0}}"#)),
        (ruta_llegada(1), format!(r#"{{{base},"cantidad":1e0}}"#)),
        (ruta_llegada(1), format!(r#"{{{base},"cantidad":"1"}}"#)),
        (ruta_llegada(1), format!(r#"{{{base},"cantidad":true}}"#)),
        (ruta_llegada(1), format!(r#"{{{base},"cantidad":null}}"#)),
        (
            ruta_llegada(1),
            format!(r#"{{{base},"cantidad":9223372036854775808}}"#),
        ),
    ] {
        let r = crudo(ruta, cuerpo.clone()).await;
        assert_eq!(r.par(), PEDIDO_INVALIDO, "{cuerpo}");
    }
    for cantidad in [0, -1, 10_000, i64::MIN, i64::MAX] {
        let r = recibir(&app, &dueno, 1, llegada(1, cantidad)).await;
        assert_eq!(r.par(), CANTIDAD_INVALIDA, "{cantidad}");
    }
    for hay in [-1, 100_000, i64::MIN, i64::MAX] {
        let r = corregir(&app, &dueno, 9, correccion(1, 4, hay, Some("conteo"))).await;
        assert_eq!(r.par(), CANTIDAD_INVALIDA, "{hay}");
    }
    // El entero más chico y el más grande, con un número nuevo y con uno ya guardado.
    for habia in [i64::MIN, i64::MIN + 4, i64::MAX, -1] {
        for (c, codigo) in [(9, "stock_cambiado"), (2, "ya_guardado")] {
            let r = corregir(&app, &dueno, c, correccion(1, habia, 4, Some("conteo"))).await;
            assert_eq!(r.json(409)["codigo"], codigo, "{habia}");
        }
    }
    assert_eq!(prueba.foto(None).await, foto);
}

/// Cada cuerpo es un objeto con nombres. La misma información en una lista, sin nombres, no está en
/// el contrato: 400, y nada se mueve.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn una_lista_en_vez_de_un_objeto_no_se_entiende(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, _) = con_pan(&prueba).await;
    let llego = json!([id(1), "unidad", 1, null]);
    let mut vistos = Vec::new();
    for (ruta, cuerpo) in [
        (ruta_llegada(1), llego.clone()),
        (ruta_compra(2), json!([llego, 5, null])),
        (ruta_correccion(3), json!([id(1), "unidad", 2, 1, "conteo"])),
    ] {
        vistos.push(poner(&app, &dueno, &ruta, cuerpo).await.estado);
    }
    assert_eq!(vistos, [400; 3], "{:?}", prueba.libro().await);
}

/// Al borde de lo que cabe en la columna: lo que no cabe no se guarda a medias, y contar lo
/// arregla.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn un_stock_al_borde_de_la_columna(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, _) = con_pan(&prueba).await;
    for (l, borde) in [(1, i64::MAX - 5), (2, i64::MIN + 5)] {
        let antes = stock_de(&app, &dueno, 1).await.0;
        // El libro suma en pasos que caben.
        prueba
            .mover(BODEGA, &id(1), "correccion", "conteo", -antes)
            .await;
        prueba
            .mover(BODEGA, &id(1), "correccion", "conteo", borde)
            .await;
        let r = listar(&app, &dueno).await.json(200);
        assert_eq!(r["productos"][0]["stock"], borde);
        if borde > 0 {
            let foto = prueba.foto(None).await;
            let r = comprar(&app, &dueno, l, compra(llegada(1, 6), Some(5), None)).await;
            assert_eq!(r.par(), NO_DISPONIBLE);
            assert_eq!(prueba.foto(None).await, foto);
        }
        let r = corregir(&app, &dueno, l, correccion(1, borde, 0, Some("conteo"))).await;
        assert_eq!(r.json(201)["stock"], 0);
    }
    let r = pedir(&app, "GET", "/v1/salud", None, None).await;
    assert_eq!(r.estado, 200);
}

/// Lo que se escribe en el proveedor: nunca 503, nada invisible guardado, y repetirlo escrito igual
/// da 200.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn proveedores_con_trampa(_: PgPoolOptions, conexion: PgConnectOptions) {
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, _) = con_pan(&prueba).await;
    let largo = "ñ".repeat(60);
    // Caben en los 16 KB de un pedido.
    let mucho_invisible = format!("{}Juan", "\u{200b}".repeat(5_000));
    for (l, (texto, queda)) in (1..).zip([
        ("\u{202e}nauJ\u{202c}", Some("nauJ")),
        ("Ju\u{ad}an\u{feff}\u{2066}\u{2069}\u{61c}", Some("Juan")),
        ("Juan\u{e0041}\u{e007f}", Some("Juan")),
        (
            "\u{3164}Juan\u{3164}\u{115f}\u{ffa0}Paz\u{1160}",
            Some("Juan Paz"),
        ),
        ("Juan\n\tPaz\r\n", Some("Juan Paz")),
        ("=HYPERLINK(\"http://x\")", Some("=HYPERLINK(\"http://x\")")),
        ("+51 900", Some("+51 900")),
        (largo.as_str(), Some(largo.as_str())),
        (mucho_invisible.as_str(), Some("Juan")),
        ("Juan\u{0}", None),
        ("\u{0}", None),
        ("\u{1b}[31mJuan", None),
        ("\u{3164}\u{115f}", None),
        ("\u{200b}", None),
        ("==--++@@", None),
        ("", None),
        ("   ", None),
        (&"ñ".repeat(61), None),
        (&"x".repeat(15_000), None),
    ]) {
        let vista: String = texto.escape_unicode().take(80).collect();
        let cuerpo = compra(llegada(1, 1), None, Some(texto));
        let inicio = Instant::now();
        let r = comprar(&app, &dueno, l, cuerpo.clone()).await;
        assert!(inicio.elapsed() < Duration::from_secs(1), "{vista}: tardó");
        let guardado = prueba
            .filas(&format!(
                "SELECT proveedor FROM compras WHERE id = '{}'",
                llegada_id(l)
            ))
            .await;
        match queda {
            Some(queda) => {
                assert_eq!(r.estado, 201, "{vista}: {}", r.texto);
                assert_eq!(guardado, [queda], "{vista}");
                comprar(&app, &dueno, l, cuerpo).await.json(200);
            }
            None => {
                assert_eq!(r.par(), PROVEEDOR_INVALIDO, "{vista}");
                assert!(guardado.is_empty(), "{vista}");
            }
        }
    }
}

// --- Una bodega que escribe mucho ---

/// Una bodega manda 80 llegadas de golpe. Otra guarda y lee entretanto en 1 segundo.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn una_avalancha_de_llegadas_no_frena_a_otra_bodega(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let _turno = sin_vecinos();
    let prueba = Prueba::nueva(conexion);
    let (app, dueno, _) = con_pan(&prueba).await;
    prueba.cuenta(OTRA_BODEGA, OTRO_CELULAR).await;
    let ajeno = prueba.sesion(OTRO_CELULAR, DISPOSITIVO, 3).await;
    guardar(&app, &ajeno, &id(1), pan()).await.json(201);
    let avalancha: Vec<_> = (0..80)
        .map(|n| {
            let (app, dueno) = (app.clone(), dueno.clone());
            tokio::spawn(async move { recibir(&app, &dueno, n, llegada(1, 1)).await.estado })
        })
        .collect();
    let mut peor = Duration::ZERO;
    let mut n = 0;
    while avalancha.iter().any(|t| !t.is_finished()) {
        let inicio = Instant::now();
        recibir(&app, &ajeno, n, llegada(1, 1)).await.json(201);
        peor = peor.max(inicio.elapsed());
        n += 1;
    }
    let mut entraron = 0;
    for pedido in avalancha {
        entraron += i64::from(pedido.await.unwrap() == 201);
    }
    assert!(peor < Duration::from_secs(3), "{peor:?} en {n} pedidos");
    assert_eq!(stock_de(&app, &dueno, 1).await, (entraron, true));
    assert_eq!(entraron, 80);
}

// --- La 004 ---

/// Lo que dejó la 004: un producto con código propio, un dueño retirado y una
/// creación que se repite después de actualizar el servidor, desde la app vieja.
#[sqlx::test(migrations = false)]
async fn una_creacion_de_la_004_se_repite_despues_de_migrar(
    _: PgPoolOptions,
    conexion: PgConnectOptions,
) {
    let prueba = Prueba::nueva(conexion);
    datos::MIGRADOR.run_to(4, &prueba.admin).await.unwrap();
    prueba.cuenta(BODEGA, CELULAR).await;
    let dueno = prueba.sesion(CELULAR, DISPOSITIVO, 1).await;
    prueba
        .sql(&format!(
            "INSERT INTO usuarios (bodega_id, celular, rol, pin_hash, activo)
             VALUES ('{BODEGA}', '{OTRO_CELULAR}', 'dueno', '{HASH_DE_PIN}', false)"
        ))
        .await;
    prueba
        .producto(BODEGA, &id(1), CODIGO, "Pan francés", "unidad", 30)
        .await;
    prueba
        .producto(BODEGA, &id(2), "2413860000017", "Yuca", "kilo", 380)
        .await;
    datos::MIGRADOR.run(&prueba.admin).await.unwrap();
    let app = prueba.servidor(CLAVE);

    let foto = prueba.foto(None).await;
    guardar(&app, &dueno, &id(1), pan()).await.json(200);
    for stock in [0, 5] {
        let r = guardar(&app, &dueno, &id(1), con(pan(), "stock", stock)).await;
        assert_eq!(r.json(409)["codigo"], "producto_cambiado");
    }
    assert_eq!(prueba.foto(None).await, foto);
    // Sin contar y en 0, cambiar de forma no deja nada en el libro.
    let en_kilo = con(con(pan(), "se_vende_por", "kilo"), "edicion", 1);
    let r = guardar(&app, &dueno, &id(1), en_kilo).await.json(200);
    assert_eq!((&r["stock"], &r["contado"]), (&json!(0), &json!(false)));
    assert!(prueba.libro().await.is_empty());
    let r = recibir(&app, &dueno, 1, llegada(2, 5)).await;
    assert_eq!(r.json(409)["codigo"], "forma_cambiada");
}
