//! Escenarios de la spec 019: cada uno junta varias reglas, como en la semana de una bodega que pone,
//! cambia, repite y quita fotos desde varios celulares, con una bodega vecina en el mismo servidor. Al
//! final, la carpeta de cada una tiene las fotos de sus productos y ninguna más.
//!
//! Escritos desde `contrato/valores.md`, con datos inventados y toda imagen hecha con código. La foto
//! `n` lleva la imagen `n`; las de la vecina, otra, aunque el identificador sea el mismo.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::collections::{BTreeMap, BTreeSet};
use std::io::ErrorKind;
use std::sync::Arc;

use axum::Router;
use comun::fotos::*;
use comun::*;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use uuid::Uuid;

const VENDEDOR: &str = "900480913";
const VECINA: &str = "0b0de6a0-0000-4000-8000-00000000000b";
const CELULAR_VECINO: &str = "900480926";
const PIN_NUEVO: &str = "739154";

/// Cada producto que tiene una: producto, foto e imagen.
type Puestas<'a> = &'a [(u32, u32, u32)];

/// Las filas de la base y los archivos del disco.
type Todo = (Vec<String>, BTreeMap<(Uuid, Uuid), Vec<u8>>);

/// Dos bodegas, su servidor y el disco donde quedan las fotos de las dos.
struct Mundo {
    app: Router,
    disco: Arc<Disco>,
    prueba: Prueba,
}

impl Mundo {
    /// La bodega de siempre, con su dueño y un vendedor, y la vecina. Ninguna tiene productos.
    async fn nuevo(conexion: PgConnectOptions) -> Self {
        let prueba = Prueba::nueva(conexion);
        prueba.cuenta(BODEGA, CELULAR).await;
        prueba.vendedor(BODEGA, VENDEDOR).await;
        prueba.cuenta(VECINA, CELULAR_VECINO).await;
        let disco = Disco::nuevo();
        Self {
            app: prueba.con_disco(&disco),
            disco,
            prueba,
        }
    }

    /// El servidor se apaga y arranca otra vez, con la misma base y la misma carpeta.
    fn reinicia(&mut self) {
        self.app = self.prueba.con_disco(&self.disco);
    }

    /// Entra con su PIN en el celular `n` y da su token.
    async fn entra(&self, quien: &str, n: u32) -> String {
        let extra = json!({ "modelo": format!("Celular {n}") });
        entrar(&self.app, quien, n, extra).await.token(201)
    }

    /// Crea los productos del 1 al `hasta`, a 4.50 la unidad, como lo hace la app: sin foto.
    async fn crea(&self, token: &str, hasta: u32) {
        for n in 1..=hasta {
            let nuevo = datos(None, &format!("Producto inventado {n}"), 450);
            let creado = guardar(&self.app, token, &id(n), nuevo).await.json(201);
            assert_eq!(creado.get("foto"), None, "{creado}");
        }
    }

    /// Pone la foto `foto`, con su imagen, y da el producto.
    async fn pone(&self, token: &str, n: u32, foto: u32, antes: Option<u32>) -> Value {
        let puesta = poner_foto(&self.app, token, n, foto, antes, &jpeg(foto)).await;
        let puesta = puesta.json(200);
        assert_eq!(puesta["id"], id(n));
        assert_eq!(puesta["foto"], foto_id(foto), "producto {n}");
        puesta
    }

    async fn quita(&self, token: &str, n: u32, foto: u32) -> Value {
        let quitada = quitar_foto(&self.app, token, n, foto).await.json(200);
        assert_eq!(quitada["id"], id(n));
        assert_eq!(quitada.get("foto"), None, "producto {n}");
        quitada
    }

    async fn no_esta(&self, token: &str, fotos: &[u32]) {
        for &foto in fotos {
            let vista = ver_foto(&self.app, token, foto).await;
            assert_eq!(vista.par(), FOTO_NO_EXISTE, "foto {foto}");
        }
    }

    async fn vende(&self, token: &str, v: u32, n: u32, cuantos: i64) -> Value {
        let total = 450 * cuantos;
        let una = venta(&[linea(n, cuantos, 450)], yape(), total);
        vender(&self.app, token, v, una).await.json(201)
    }

    /// Los productos de esa bodega tienen esas fotos y ninguna otra: en la base, en la lista y al
    /// pedirlas.
    async fn tiene(&self, bodega: &str, token: &str, puestas: Puestas<'_>) {
        let esperado: Vec<_> = puestas
            .iter()
            .map(|(n, foto, _)| format!("{}|{}", id(*n), foto_id(*foto)))
            .collect();
        let en_la_base = format!(
            "SELECT id || '|' || foto FROM productos
              WHERE bodega_id = '{bodega}' AND foto IS NOT NULL ORDER BY id"
        );
        assert_eq!(self.prueba.filas(&en_la_base).await, esperado, "{bodega}");

        let lista = listar(&self.app, token).await.json(200);
        assert_eq!(lista["hay_mas"], false);
        let productos = lista["productos"].as_array().unwrap().iter();
        let mut en_la_lista: Vec<_> = productos
            .filter_map(|p| {
                let foto = p.get("foto")?.as_str().unwrap();
                Some(format!("{}|{foto}", p["id"].as_str().unwrap()))
            })
            .collect();
        en_la_lista.sort();
        assert_eq!(en_la_lista, esperado, "{bodega}");

        for &(_, foto, imagen) in puestas {
            es_la(imagen, ver_foto(&self.app, token, foto).await.jpeg());
        }
    }

    /// Eso mismo, y en su carpeta no falta ni sobra ningún archivo.
    async fn cuadra(&self, bodega: &str, token: &str, puestas: Puestas<'_>) {
        self.tiene(bodega, token, puestas).await;
        self.disco.quieto().await;
        let mut esperadas: Vec<_> = puestas.iter().map(|(_, foto, _)| foto_id(*foto)).collect();
        esperadas.sort();
        assert_eq!(self.disco.hay(bodega), esperadas, "la carpeta de {bodega}");
        assert_eq!(self.prueba.en_uso(bodega).await, esperadas, "{bodega}");
    }

    /// En el disco no hay nada fuera de esas dos carpetas.
    fn nada_mas(&self) {
        let suyas = self.disco.hay(BODEGA).len() + self.disco.hay(VECINA).len();
        assert_eq!(self.disco.todo().len(), suyas);
    }

    /// Todas las filas menos las de `sesiones`, que anotan su uso, y todo el disco.
    async fn todo(&self) -> Todo {
        let mut filas = self.prueba.foto(None).await;
        filas.retain(|fila| !fila.starts_with("sesiones "));
        (filas, self.disco.todo())
    }

    /// Nada cambió desde [`Mundo::todo`].
    async fn sigue(&self, como_estaba: &Todo) {
        let ahora = self.todo().await;
        assert_eq!(ahora.0, como_estaba.0);
        assert!(ahora.1 == como_estaba.1, "cambió el disco");
    }

    async fn stock(&self, token: &str, n: u32) -> i64 {
        let producto = en_lista(&self.app, token, n).await;
        producto["stock"].as_i64().unwrap()
    }
}

/// El catálogo de un celular: lo que ya bajó y hasta qué versión.
struct Catalogo {
    productos: BTreeMap<String, Value>,
    hasta: i64,
}

impl Catalogo {
    fn vacio() -> Self {
        Self {
            productos: BTreeMap::new(),
            hasta: 0,
        }
    }

    /// Baja lo que cambió, como la app: el producto que llega reemplaza entero al que tenía. Da
    /// cuáles llegaron.
    async fn se_pone_al_dia(&mut self, app: &Router, token: &str) -> BTreeSet<String> {
        let mut llegaron = BTreeSet::new();
        loop {
            let ruta = format!("/v1/productos?desde={}", self.hasta);
            let lista = pedir(app, "GET", &ruta, Some(token), None).await.json(200);
            for producto in lista["productos"].as_array().unwrap() {
                let cual = producto["id"].as_str().unwrap().to_owned();
                self.hasta = self.hasta.max(producto["version"].as_i64().unwrap());
                self.productos.insert(cual.clone(), producto.clone());
                llegaron.insert(cual);
            }
            if lista["hay_mas"] == false {
                return llegaron;
            }
        }
    }

    fn foto_de(&self, n: u32) -> Option<&str> {
        self.productos[&id(n)].get("foto")?.as_str()
    }
}

/// Dos celulares ponen, intercambian, devuelven y quitan fotos, con respuestas que se pierden, mientras
/// un tercero pasa la semana apagado. El viernes le llega de una vez cómo quedó cada producto.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn la_semana_del_celular_apagado(_: PgPoolOptions, conexion: PgConnectOptions) {
    let casa = Mundo::nuevo(conexion).await;
    let dueno = casa.entra(CELULAR, 1).await;
    let vende = casa.entra(VENDEDOR, 2).await;
    let apagado = casa.entra(CELULAR, 3).await;
    let vecina = casa.entra(CELULAR_VECINO, 4).await;
    casa.crea(&dueno, 7).await;
    casa.crea(&vecina, 3).await;
    let del_vecino = poner_foto(&casa.app, &vecina, 1, 1, None, &jpeg(31)).await;
    del_vecino.json(200);

    // Lunes. El tercero alcanza a bajar tres fotos y se apaga.
    casa.pone(&dueno, 1, 1, None).await;
    casa.pone(&vende, 2, 2, None).await;
    casa.pone(&dueno, 3, 3, None).await;
    let mut viejo = Catalogo::vacio();
    assert_eq!(viejo.se_pone_al_dia(&casa.app, &apagado).await.len(), 7);
    assert_eq!(viejo.foto_de(3), Some(foto_id(3).as_str()));
    assert_eq!(viejo.foto_de(4), None);

    // Martes. La del 4 entra, pero al vendedor no le llega la respuesta. El dueño la ve, la quita, y
    // recién ahí el celular del vendedor la envía otra vez: el producto no tiene ninguna, y entra.
    casa.pone(&vende, 4, 4, None).await;
    casa.quita(&dueno, 4, 4).await;
    casa.no_esta(&vende, &[4]).await;
    casa.pone(&vende, 4, 4, None).await;
    es_la(4, ver_foto(&casa.app, &dueno, 4).await.jpeg());

    // Miércoles. La 1 y la 3 están cruzadas. Mientras el 1 la tenga, la 1 no puede ir en el 3.
    let como_estaba = casa.todo().await;
    let cruzada = poner_foto(&casa.app, &dueno, 3, 1, Some(3), &jpeg(1)).await;
    assert_eq!(cruzada.par(), PEDIDO_INVALIDO);
    casa.sigue(&como_estaba).await;
    // Quitándola primero, sí; y la 3, que quedó libre, va en el 1.
    casa.quita(&dueno, 1, 1).await;
    casa.pone(&dueno, 3, 1, Some(3)).await;
    casa.no_esta(&dueno, &[3]).await;
    casa.pone(&vende, 1, 3, None).await;

    // Jueves. El 2 pasa a la 6 y vuelve a la 2, que ya se había borrado.
    casa.pone(&vende, 2, 6, Some(2)).await;
    casa.no_esta(&dueno, &[2]).await;
    let de_vuelta = casa.pone(&dueno, 2, 2, Some(6)).await;
    casa.no_esta(&dueno, &[6]).await;
    // El vendedor vende dos, y cambia el precio con la edición que vio el lunes: las fotos no la mueven.
    assert_eq!(de_vuelta["edicion"], 1);
    let vendidos = casa.vende(&vende, 1, 2, 2).await;
    assert_eq!(vendidos["productos"][0]["foto"], foto_id(2));
    let editado = con(datos(None, "Producto inventado 2", 480), "edicion", 1);
    let editado = guardar(&casa.app, &vende, &id(2), editado).await.json(200);
    assert_eq!(
        (&editado["foto"], &editado["precio"], &editado["edicion"]),
        (&json!(foto_id(2)), &json!(480), &json!(2))
    );
    // En el 5 prueban una y se arrepienten.
    casa.pone(&dueno, 5, 5, None).await;
    casa.pone(&dueno, 5, 7, Some(5)).await;
    casa.quita(&vende, 5, 7).await;

    // Viernes. El tercero se prende: le llegan los cinco que cambiaron, una vez cada uno.
    let llegaron = viejo.se_pone_al_dia(&casa.app, &apagado).await;
    assert_eq!(llegaron, (1..=5).map(id).collect());
    let mut de_cero = Catalogo::vacio();
    de_cero.se_pone_al_dia(&casa.app, &dueno).await;
    assert_eq!(viejo.productos, de_cero.productos);
    for (n, foto) in [(1, Some(3)), (2, Some(2)), (3, Some(1)), (4, Some(4))]
        .into_iter()
        .chain([(5, None), (6, None), (7, None)])
    {
        assert_eq!(viejo.foto_de(n), foto.map(foto_id).as_deref(), "el {n}");
    }

    // Cada celular tenía en cola la última que puso, y la repite con lo que veía entonces. Ya están:
    // no cambia nada, ni le llega nada a nadie.
    let como_estaba = casa.todo().await;
    for (token, n, foto, antes) in [
        (&vende, 1, 3, None),
        (&dueno, 2, 2, Some(6)),
        (&dueno, 3, 1, Some(3)),
        (&vende, 4, 4, None),
    ] {
        casa.pone(token, n, foto, antes).await;
    }
    casa.quita(&vende, 5, 7).await;
    assert!(viejo.se_pone_al_dia(&casa.app, &apagado).await.is_empty());
    casa.sigue(&como_estaba).await;

    let quedan = [(1, 3, 3), (2, 2, 2), (3, 1, 1), (4, 4, 4)];
    casa.cuadra(BODEGA, &apagado, &quedan).await;
    casa.cuadra(VECINA, &vecina, &[(1, 1, 31)]).await;
    casa.nada_mas();
    assert_eq!(casa.stock(&dueno, 2).await, -2);
}

/// El vendedor pierde su celular con una venta y tres pedidos de fotos por enviar. El dueño lo cierra,
/// cambia su propio PIN y presta su celular a la vecina, que tiene productos y fotos con los mismos
/// identificadores.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn el_celular_perdido_y_el_prestado(_: PgPoolOptions, conexion: PgConnectOptions) {
    let casa = Mundo::nuevo(conexion).await;
    let dueno = casa.entra(CELULAR, 1).await;
    let perdido = casa.entra(VENDEDOR, 2).await;
    let segundo = casa.entra(CELULAR, 3).await;
    casa.crea(&dueno, 5).await;
    for (n, foto) in [(1, 1), (2, 2), (3, 3)] {
        casa.pone(&perdido, n, foto, None).await;
    }
    casa.pone(&segundo, 4, 4, None).await;

    // Lo que el perdido no alcanzó a enviar: una venta, y poner, cambiar y quitar.
    let pendiente = venta(&[linea(1, 3, 450)], yape(), 1_350);
    let celulares = ver_celulares(&casa.app, &dueno).await.json(200);
    let suyo = celulares["celulares"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["modelo"] == "Celular 2")
        .unwrap()["id"]
        .as_str()
        .unwrap()
        .to_owned();
    let cerrado = cerrar_celular(&casa.app, &dueno, &suyo).await;
    let quedan = cerrado.json(200)["celulares"].as_array().unwrap().len();
    assert_eq!(quedan, 2, "{}", cerrado.texto);

    // Con otro celular, el vendedor sigue: cambia una de las que había puesto con el perdido.
    let nuevo = casa.entra(VENDEDOR, 5).await;
    casa.pone(&nuevo, 2, 12, Some(2)).await;

    // El perdido encuentra señal. La venta que ya ocurrió entra y no le cuenta nada de los productos;
    // de las fotos, nada.
    let entro = vender(&casa.app, &perdido, 1, pendiente).await;
    entregada(&entro, 201, 1, 1_350);
    for (n, foto, antes) in [(5, 5, None), (1, 11, Some(1)), (3, 3, None)] {
        let puesta = poner_foto(&casa.app, &perdido, n, foto, antes, &jpeg(foto)).await;
        assert_eq!(puesta.par(), CERRADA_POR_EL_DUENO, "el {n}");
    }
    let quitada = quitar_foto(&casa.app, &perdido, 3, 3).await;
    assert_eq!(quitada.par(), CERRADA_POR_EL_DUENO);
    for foto in [1, 12, 99] {
        let vista = ver_foto(&casa.app, &perdido, foto).await;
        assert_eq!(vista.par(), CERRADA_POR_EL_DUENO, "foto {foto}");
    }
    let quedan = [(1, 1, 1), (2, 12, 12), (3, 3, 3), (4, 4, 4)];
    casa.cuadra(BODEGA, &nuevo, &quedan).await;

    // El dueño cambia su PIN: su segundo celular queda fuera; el vendedor, no.
    let cambio = cambiar_pin(&casa.app, &dueno, PIN, PIN_NUEVO).await;
    assert_eq!(cambio.estado, 204, "{}", cambio.texto);
    let vista = ver_foto(&casa.app, &segundo, 4).await;
    assert_eq!(vista.par(), SESION_CERRADA);
    let quitada = quitar_foto(&casa.app, &segundo, 4, 4).await;
    assert_eq!(quitada.par(), SESION_CERRADA);
    casa.pone(&nuevo, 5, 15, None).await;

    // Sale, y en ese mismo celular entra la vecina. Lo que pide es suyo o no está.
    assert_eq!(salir(&casa.app, &dueno).await.estado, 204);
    let vecina = casa.entra(CELULAR_VECINO, 1).await;
    casa.no_esta(&vecina, &[1, 3, 4, 12, 15]).await;
    casa.crea(&vecina, 3).await;
    for (n, foto, imagen) in [(1, 1, 31), (2, 15, 32), (3, 3, 33)] {
        let puesta = poner_foto(&casa.app, &vecina, n, foto, None, &jpeg(imagen)).await;
        puesta.json(200);
    }
    // Los productos 4 y 5 no son suyos, aunque adivine su foto.
    for (n, foto) in [(4, 4), (5, 15)] {
        let quitada = quitar_foto(&casa.app, &vecina, n, foto).await;
        assert_eq!(quitada.par(), PRODUCTO_NO_EXISTE, "el {n}");
    }
    // Quita la 1, que también se llama así donde el dueño, y cambia la 3.
    casa.quita(&vecina, 1, 1).await;
    casa.pone(&vecina, 3, 34, Some(3)).await;
    // Con el token de antes, ese celular ya no es del dueño.
    let vista = ver_foto(&casa.app, &dueno, 1).await;
    assert_eq!(vista.par(), SESION_CERRADA);

    // El dueño vuelve a entrar con su PIN nuevo, y todo lo suyo sigue.
    let vuelve = con(ingreso(CELULAR, PIN_NUEVO), "dispositivo", aparato(6));
    let vuelve = pedir(&casa.app, "POST", "/v1/sesiones", None, Some(vuelve)).await;
    let dueno = vuelve.token(201);
    let quedan = [(1, 1, 1), (2, 12, 12), (3, 3, 3), (4, 4, 4), (5, 15, 15)];
    casa.cuadra(BODEGA, &dueno, &quedan).await;
    casa.cuadra(VECINA, &vecina, &[(2, 15, 32), (3, 34, 34)])
        .await;
    casa.nada_mas();
    assert_eq!(casa.stock(&dueno, 1).await, -3);
}

/// Una noche el disco no deja borrar, el servidor se reinicia así, y al día siguiente casi no queda
/// lugar y falta un archivo. Lo que se quitó sigue quitado aunque su archivo esté, y lo que sobra de una
/// bodega se va cuando ella pone otra, no cuando la vecina lo hace.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn la_noche_en_que_el_disco_no_borraba(_: PgPoolOptions, conexion: PgConnectOptions) {
    let mut casa = Mundo::nuevo(conexion).await;
    let dueno = casa.entra(CELULAR, 1).await;
    let vende = casa.entra(VENDEDOR, 2).await;
    let vecina = casa.entra(CELULAR_VECINO, 3).await;
    casa.crea(&dueno, 6).await;
    casa.crea(&vecina, 3).await;
    for n in 1..=5 {
        casa.pone(&dueno, n, n, None).await;
    }
    for (n, imagen) in [(1, 31), (2, 32)] {
        let puesta = poner_foto(&casa.app, &vecina, n, n, None, &jpeg(imagen)).await;
        puesta.json(200);
    }

    // Quitar vale igual: el archivo se queda, y nadie lo ve. Poner, no: no pudo limpiar.
    casa.disco
        .falla(Paso::DejarSolo, Vez::Todas, ErrorKind::PermissionDenied);
    casa.quita(&vende, 1, 1).await;
    casa.quita(&dueno, 2, 2).await;
    for (token, n, foto, antes) in [(&dueno, 3, 13, Some(3)), (&vecina, 3, 3, None)] {
        let puesta = poner_foto(&casa.app, token, n, foto, antes, &jpeg(foto)).await;
        assert_eq!(puesta.par(), NO_DISPONIBLE, "el {n}");
    }
    let sobran = |casa: &Mundo| {
        let hay = casa.disco.hay(BODEGA);
        [1, 2].iter().all(|&foto| hay.contains(&foto_id(foto)))
    };
    assert!(sobran(&casa));
    casa.no_esta(&vende, &[1, 2, 13]).await;

    // Se reinicia, todavía dañado.
    casa.reinicia();
    casa.no_esta(&vende, &[1, 2, 13]).await;
    casa.tiene(BODEGA, &vende, &[(3, 3, 3), (4, 4, 4), (5, 5, 5)])
        .await;
    casa.tiene(VECINA, &vecina, &[(1, 1, 31), (2, 2, 32)]).await;

    // Se arregla. La vecina envía la suya otra vez, y no toca lo que le sobra a la otra bodega.
    casa.disco.se_repara();
    let puesta = poner_foto(&casa.app, &vecina, 3, 3, None, &jpeg(33)).await;
    puesta.json(200);
    assert!(sobran(&casa));
    let de_la_vecina = [(1, 1, 31), (2, 2, 32), (3, 3, 33)];
    casa.cuadra(VECINA, &vecina, &de_la_vecina).await;

    // Al día siguiente falta un byte para poder guardar, y se perdió el archivo de la 5.
    casa.disco.quedan_libres(LIBRE_MINIMO - 1);
    casa.disco.perder(BODEGA, &foto_id(5));
    casa.no_esta(&dueno, &[5]).await;
    let la_4 = en_lista(&casa.app, &dueno, 4).await;
    let la_5 = en_lista(&casa.app, &dueno, 5).await;
    assert_eq!(la_5["foto"], foto_id(5));
    // Repetir la 4 no escribe nada, así que vale. La 5 hay que escribirla, y no hay dónde.
    assert_eq!(casa.pone(&vende, 4, 4, None).await, la_4);
    let otra_vez = poner_foto(&casa.app, &vende, 5, 5, None, &jpeg(5)).await;
    assert_eq!(otra_vez.par(), SIN_LUGAR);
    assert_eq!(en_lista(&casa.app, &dueno, 5).await, la_5);
    // Quitar libera lugar: nunca se niega.
    casa.quita(&dueno, 4, 4).await;
    casa.disco.quieto().await;
    assert!(!casa.disco.hay(BODEGA).contains(&foto_id(4)));
    casa.vende(&vende, 1, 5, 1).await;

    // Con lugar otra vez, la 5 vuelve, y para los celulares no cambió: es la misma foto.
    casa.disco.quedan_libres(LIBRE_MINIMO);
    let la_5 = en_lista(&casa.app, &dueno, 5).await;
    assert_eq!(casa.pone(&vende, 5, 5, None).await, la_5);
    es_la(5, ver_foto(&casa.app, &dueno, 5).await.jpeg());
    // El dueño se arrepiente de haber quitado la 1. Al ponerla se va todo lo que sobraba.
    casa.pone(&dueno, 1, 1, None).await;
    casa.no_esta(&dueno, &[2, 4, 13]).await;

    let quedan = [(1, 1, 1), (3, 3, 3), (5, 5, 5)];
    casa.cuadra(BODEGA, &dueno, &quedan).await;
    casa.cuadra(VECINA, &vecina, &de_la_vecina).await;
    casa.nada_mas();
    assert_eq!(casa.stock(&dueno, 5).await, -1);
}

/// Una tarde de mala señal: se cortan una foto ya escrita, otra a medio subir y un «quitar» que
/// esperaba a la base, y una más vence porque el disco se trabó. Cada celular vuelve a enviar lo suyo,
/// en desorden y con el servidor recién reiniciado.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn la_tarde_de_los_cortes(_: PgPoolOptions, conexion: PgConnectOptions) {
    let mut casa = Mundo::nuevo(conexion).await;
    let dueno = casa.entra(CELULAR, 1).await;
    let vende = casa.entra(VENDEDOR, 2).await;
    let vecina = casa.entra(CELULAR_VECINO, 3).await;
    casa.crea(&dueno, 5).await;
    casa.crea(&vecina, 1).await;
    for n in 1..=3 {
        casa.pone(&dueno, n, n, None).await;
    }
    let puesta = poner_foto(&casa.app, &vecina, 1, 11, None, &jpeg(31)).await;
    puesta.json(200);

    // El dueño cambia la del 1 y se corta con el archivo ya escrito: sigue la de antes.
    let van = casa.disco.van(Paso::Guardar);
    let hielo = casa.disco.congela_al_terminar(Paso::Guardar, Vez::La(1));
    let cortada = poniendo(&casa.app, &dueno, (1, 11, Some(1)), jpeg(11));
    casa.disco.llegan(Paso::Guardar, van + 1).await;
    cortada.abort();
    assert!(cortada.await.is_err_and(|e| e.is_cancelled()));
    drop(hielo);
    casa.disco.quieto().await;
    casa.tiene(BODEGA, &vende, &[(1, 1, 1), (2, 2, 2), (3, 3, 3)])
        .await;
    assert!(casa.disco.hay(BODEGA).contains(&foto_id(11)), "sobra una");
    // La 11 de la vecina está bien puesta; la de esta bodega, no.
    casa.no_esta(&dueno, &[11]).await;
    es_la(31, ver_foto(&casa.app, &vecina, 11).await.jpeg());

    // El vendedor se queda sin señal con la del 4 a medio subir. No deja nada ni ocupa la fila.
    let (cuerpo, remitente) = a_medias(&jpeg(14)[..200]);
    let cortada = poniendo(&casa.app, &vende, (4, 14, None), cuerpo);
    remitente.espera_que_lo_lean().await;
    cortada.abort();
    assert!(cortada.await.is_err_and(|e| e.is_cancelled()));
    drop(remitente);

    // El dueño quita la del 2 y se corta mientras la base estaba ocupada. No sabe si entró; repetirlo
    // vale en los dos casos.
    let candado = con_candado(&casa.prueba).await;
    let cortada = {
        let (app, dueno) = (casa.app.clone(), dueno.clone());
        tokio::spawn(async move { quitar_foto(&app, &dueno, 2, 2).await })
    };
    assert!(detenidos(&casa.prueba, 1, std::slice::from_ref(&cortada)).await);
    cortada.abort();
    assert!(cortada.await.is_err_and(|e| e.is_cancelled()));
    candado.rollback().await.unwrap();
    casa.quita(&dueno, 2, 2).await;
    casa.no_esta(&vende, &[2]).await;

    // El disco se traba al escribir la 13: vence su plazo. Mientras, se vende y se ve la que ya estaba.
    let van = casa.disco.van(Paso::Guardar);
    let hielo = casa.disco.congela(Paso::Guardar, Vez::La(1));
    let trabada = poniendo(&casa.app, &vende, (3, 13, Some(3)), jpeg(13));
    casa.disco.llegan(Paso::Guardar, van + 1).await;
    let vendido = casa.vende(&dueno, 1, 3, 2).await;
    assert_eq!(vendido["productos"][0]["foto"], foto_id(3));
    es_la(3, ver_foto(&casa.app, &dueno, 3).await.jpeg());
    assert_eq!(trabada.await.unwrap().par(), NO_DISPONIBLE);
    // Se destraba y la escribe tarde. El vendedor ya había elegido otra, la 23, y es la que vale.
    drop(hielo);
    casa.disco.quieto().await;
    assert_eq!(en_lista(&casa.app, &dueno, 3).await["foto"], foto_id(3));
    casa.pone(&vende, 3, 23, Some(3)).await;
    casa.cuadra(BODEGA, &dueno, &[(1, 1, 1), (3, 23, 23)]).await;

    // Con el servidor recién reiniciado llega lo que estaba en cola. La 13 se quedó en el camino: ya no
    // es la foto que se veía.
    casa.reinicia();
    casa.pone(&vende, 4, 14, None).await;
    let tarde = poner_foto(&casa.app, &vende, 3, 13, Some(3), &jpeg(13)).await;
    let ahora = en_lista(&casa.app, &dueno, 3).await;
    choque(&tarde, FOTO_CAMBIADA, &ahora);
    casa.pone(&dueno, 1, 11, Some(1)).await;
    casa.quita(&dueno, 2, 2).await;

    let quedan = [(1, 11, 11), (3, 23, 23), (4, 14, 14)];
    casa.cuadra(BODEGA, &vende, &quedan).await;
    casa.cuadra(VECINA, &vecina, &[(1, 11, 31)]).await;
    casa.nada_mas();
    assert_eq!(casa.stock(&dueno, 3).await, -2);
}

/// Una bodega con 2 999 fotos y tres celulares que quieren poner más a la vez: siempre entra una por
/// cada lugar, y nunca queda en la base ni en la carpeta una de más.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn el_ultimo_lugar_para_una_foto(_: PgPoolOptions, conexion: PgConnectOptions) {
    let casa = Mundo::nuevo(conexion).await;
    casa.prueba
        .sql(&format!(
            "INSERT INTO productos (bodega_id, id, codigo, nombre, se_vende_por, precio, version)
             SELECT '{BODEGA}', ('94094c70-0000-4000-8000-' || lpad(n::text, 12, '0'))::uuid,
                    '2413' || lpad(n::text, 9, '0'), 'Producto ' || n, 'unidad', 450, n
               FROM generate_series(1, 3010) n;
             UPDATE bodegas SET version = 3010 WHERE id = '{BODEGA}';
             UPDATE productos
                SET foto = ('f0700000-0000-4000-8000-' || lpad(version::text, 12, '0'))::uuid
              WHERE bodega_id = '{BODEGA}' AND version <= 2999"
        ))
        .await;
    let una = jpeg(1);
    for foto in 1..=2_999 {
        casa.disco.sembrar(BODEGA, &foto_id(foto), &una);
    }
    let vecina = casa.entra(CELULAR_VECINO, 4).await;
    casa.crea(&vecina, 1).await;
    let celulares = [
        casa.entra(CELULAR, 1).await,
        casa.entra(VENDEDOR, 2).await,
        casa.entra(CELULAR, 3).await,
    ];
    let cuantas = async || {
        casa.disco.quieto().await;
        let (hay, en_uso) = (casa.disco.hay(BODEGA), casa.prueba.en_uso(BODEGA).await);
        assert_eq!(hay, en_uso);
        hay.len()
    };

    // Cada uno, en un producto distinto. Queda un lugar por ronda: el primero, y después el que deja
    // la que se quita.
    let mut faltan = vec![(0, 3_001), (1, 3_002), (2, 3_003)];
    let mut entraron = Vec::new();
    for ronda in 1..=3_u32 {
        let pedidos: Vec<_> = faltan
            .iter()
            .map(|&(de, n)| poniendo(&casa.app, &celulares[de], (n, n, None), jpeg(n)))
            .collect();
        let de_la_vecina = (1, 100 + ronda, (ronda > 1).then_some(99 + ronda));
        let de_la_vecina = poniendo(&casa.app, &vecina, de_la_vecina, jpeg(30 + ronda));
        let mut siguen = Vec::new();
        for (pedido, (de, n)) in pedidos.into_iter().zip(faltan) {
            let respuesta = pedido.await.unwrap();
            if respuesta.estado == 200 {
                assert_eq!(respuesta.json(200)["foto"], foto_id(n));
                entraron.push(n);
            } else {
                // La lista llega por partes: el producto `n`, que nadie tocó, está en la versión `n`.
                let ruta = format!("/v1/productos?desde={}", n - 1);
                let lista = pedir(&casa.app, "GET", &ruta, Some(&celulares[de]), None).await;
                let sin_foto = lista.json(200)["productos"][0].clone();
                assert_eq!(sin_foto["id"], id(n));
                assert_eq!(sin_foto.get("foto"), None);
                choque(&respuesta, TOPE_DE_FOTOS, &sin_foto);
                siguen.push((de, n));
            }
        }
        assert_eq!(entraron.len(), ronda as usize, "ronda {ronda}");
        // A la vecina no le toca ese tope.
        de_la_vecina.await.unwrap().json(200);
        assert_eq!(cuantas().await, 3_000, "ronda {ronda}");
        casa.quita(&celulares[0], ronda, ronda).await;
        assert_eq!(cuantas().await, 2_999, "ronda {ronda}");
        faltan = siguen;
    }

    // Con un lugar libre, uno lo ocupa y los otros cambian la suya a la vez: cambiar no suma.
    let juntas = [
        (0, 3_004, 3_004, None),
        (1, 10, 4_010, Some(10)),
        (2, 11, 4_011, Some(11)),
    ];
    let pedidos = juntas.map(|(de, n, foto, antes)| {
        poniendo(&casa.app, &celulares[de], (n, foto, antes), jpeg(foto))
    });
    for (pedido, (_, n, foto, _)) in pedidos.into_iter().zip(juntas) {
        let puesta = pedido.await.unwrap().json(200);
        assert_eq!(
            (&puesta["id"], &puesta["foto"]),
            (&json!(id(n)), &json!(foto_id(foto)))
        );
    }
    assert_eq!(cuantas().await, 3_000);

    for (_, _, foto, _) in juntas {
        es_la(foto, ver_foto(&casa.app, &celulares[1], foto).await.jpeg());
    }
    for foto in entraron {
        es_la(foto, ver_foto(&casa.app, &celulares[2], foto).await.jpeg());
    }
    casa.no_esta(&celulares[0], &[1, 2, 3, 10, 11]).await;
    casa.cuadra(VECINA, &vecina, &[(1, 103, 33)]).await;
    casa.nada_mas();
}
