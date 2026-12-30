//! Escenarios de la spec 023, parte 2: la mercadería que anotan los vendedores, que el dueño completa o anula
//! mientras se sigue vendiendo, contando y cambiando de gente y de plan. Al final, lo que hay, lo que cuesta,
//! las compras del mes y lo que se ganó se comparan con un cuaderno llevado aparte, y además van escritos a
//! mano.
//!
//! Escritos desde `02-requerimientos.md` (S8 y CO-08) y `contrato/valores.md` de la 023, y los de la 005,
//! 006, 014 y 016, con datos inventados. Los días no se esperan: [`Mundo::pasa`] corre hacia atrás todo lo
//! que guarda la base.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use std::collections::BTreeMap;

use axum::Router;
use comun::panel::*;
use comun::*;
use serde_json::{Value, json};
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};

const HORA: i64 = 60 * MINUTO;

const DUENO: &str = "900000001";
const MARIA: &str = "900000002";
const LUIS: &str = "900000003";
const DISTRIBUIDORA: &str = "Distribuidora de ejemplo";
const MOLINO: &str = "Molino inventado";

const COMPRA_ANULADA: Fallo = (
    409,
    r#"{"codigo":"compra_anulada","mensaje":"Esa compra ya está anulada."}"#,
);
const COMPRA_YA_COMPLETADA: Fallo = (
    409,
    r#"{"codigo":"compra_ya_completada","mensaje":"Esa compra ya dice cuánto pagaste. Si está mal, anúlala y anótala otra vez."}"#,
);
const RETIRADO: Fallo = (
    401,
    r#"{"codigo":"sesion_cerrada","mensaje":"El dueño de la bodega te quitó el acceso."}"#,
);
const SIN_VENDEDORES: Fallo = (
    401,
    r#"{"codigo":"sesion_cerrada","mensaje":"La bodega cambió de plan y sus vendedores ya no pueden entrar. Habla con el dueño."}"#,
);

const LECHE: u32 = 1;
const PAN: u32 = 2;
const ARROZ: u32 = 3;
const JABON: u32 = 4;

/// Código, nombre, precio y cuánto se contó hace dos días.
const MOSTRADOR: [(&str, &str, i64, i64); 4] = [
    ("7751271021975", "Leche", 450, 10),
    ("96385074", "Pan", 30, 46),
    ("7750000000014", "Arroz", 560, 0),
    ("0036000291452", "Jabón", 100, 0),
];

// --- La cuenta aparte ---

/// Mercadería que llegó.
#[derive(Clone, Debug)]
struct Llegada {
    producto: u32,
    kilo: bool,
    cantidad: i64,
    /// Su lugar entre todo lo que se guardó.
    puesto: usize,
    pagado: Option<i64>,
    proveedor: Option<&'static str>,
    /// El vendedor que la anotó. Vacío: el dueño.
    anoto: Option<&'static str>,
    /// Si está anulada, y si al anularla se restó.
    anulada: Option<bool>,
}

/// Lo que costó algo: lo pagado y cuánto fue.
type Costo = (i64, i64);

#[derive(Clone, Debug)]
struct Producto {
    precio: i64,
    kilo: bool,
    stock: i64,
    /// El último conteo o corrección: su puesto y su hora.
    contado: (usize, i64),
    /// Los costos escritos a mano, con su puesto y su forma.
    a_mano: Vec<(usize, bool, Costo)>,
}

/// Una línea vendida: producto, unidades o gramos, importe y lo que costó al llegar la venta.
#[derive(Clone, Copy, Debug)]
struct Linea {
    producto: u32,
    cantidad: i64,
    importe: i64,
    costo: Option<i64>,
}

/// Una venta hecha en un celular, enviada o no.
#[derive(Clone, Debug)]
struct Venta {
    v: u32,
    hecha: i64,
    lineas: Vec<Linea>,
    /// El cuerpo de cada línea, con el precio de ese momento.
    pedidas: Vec<Value>,
}

impl Venta {
    fn total(&self) -> i64 {
        self.lineas.iter().map(|l| l.importe).sum()
    }
}

/// Lo que debe pasar, según la spec, sin mirar el servidor.
#[derive(Clone, Default)]
struct Cuaderno {
    puesto: usize,
    productos: BTreeMap<u32, Producto>,
    llegadas: BTreeMap<u32, Llegada>,
    /// Las que entraron, con sus marcas.
    ventas: BTreeMap<u32, (Venta, Vec<&'static str>)>,
}

/// Lo que cuesta esa cantidad: al céntimo más cercano, y la mitad sube.
fn cuesta(cantidad: i64, (pagado, llego): Costo) -> i64 {
    (2 * cantidad * pagado + llego) / (2 * llego)
}

impl Cuaderno {
    fn sigue(&mut self) -> usize {
        self.puesto += 1;
        self.puesto
    }

    /// El de la última compra que vale, o el que se escribió después de ella, como se vende hoy.
    fn costo(&self, producto: u32) -> Option<Costo> {
        let p = &self.productos[&producto];
        let de_compras = self.llegadas.values().filter_map(|l| {
            let vale = l.producto == producto && l.kilo == p.kilo && l.anulada.is_none();
            l.pagado
                .filter(|_| vale)
                .map(|pagado| (l.puesto, (pagado, l.cantidad)))
        });
        let a_mano = p.a_mano.iter().filter(|(_, kilo, _)| *kilo == p.kilo);
        let todos = de_compras.chain(a_mano.map(|(puesto, _, costo)| (*puesto, *costo)));
        todos.max().map(|(_, costo)| costo)
    }

    /// Entra una venta: resta, y cada línea se queda con lo que cuesta ahora.
    fn vende(&mut self, venta: &Venta, tras_un_cierre: bool) {
        let mut venta = venta.clone();
        let mut marcas = Vec::new();
        self.sigue();
        for linea in &mut venta.lineas {
            linea.costo = self
                .costo(linea.producto)
                .map(|costo| cuesta(linea.cantidad, costo));
            let p = self.productos.get_mut(&linea.producto).unwrap();
            p.stock -= linea.cantidad;
            if p.contado.1 > venta.hecha + 5 * MINUTO {
                marcas = vec!["llego_tras_contar"];
            }
        }
        if tras_un_cierre {
            marcas.push("tras_un_cierre");
        }
        self.ventas.insert(venta.v, (venta, marcas));
    }

    /// Anula una compra: da si se restó, y si es la primera vez.
    fn anula(&mut self, l: u32) -> (bool, bool) {
        let llegada = self.llegadas[&l].clone();
        if let Some(resto) = llegada.anulada {
            return (resto, false);
        }
        let p = self.productos.get_mut(&llegada.producto).unwrap();
        let resto = p.contado.0 < llegada.puesto && p.kilo == llegada.kilo;
        if resto {
            p.stock -= llegada.cantidad;
        }
        self.llegadas.get_mut(&l).unwrap().anulada = Some(resto);
        self.sigue();
        (resto, true)
    }

    /// Una compra como la ve el dueño, sin su día.
    fn compra(&self, l: u32) -> Value {
        let llegada = &self.llegadas[&l];
        json!({
            "id": llegada_id(l), "producto_id": id(llegada.producto),
            "nombre": MOSTRADOR[llegada.producto as usize - 1].1,
            "se_vende_por": forma(llegada.kilo), "cantidad": llegada.cantidad,
            "pagado": llegada.pagado, "proveedor": llegada.proveedor, "anoto": llegada.anoto,
        })
    }

    /// Las que no están anuladas, de la última a la primera.
    fn compras(&self) -> Vec<u32> {
        let mut valen: Vec<u32> = self.llegadas.keys().copied().collect();
        valen.retain(|l| self.llegadas[l].anulada.is_none());
        valen.sort_by_key(|l| std::cmp::Reverse(self.llegadas[l].puesto));
        valen
    }

    /// Lo que se ganó en una venta. Nada, si no se sabe lo que costó ninguna línea.
    fn gano(&self, v: u32) -> Option<i64> {
        let lineas = &self.ventas[&v].0.lineas;
        let con_costo: Vec<i64> = lineas
            .iter()
            .filter_map(|l| Some(l.importe - l.costo?))
            .collect();
        (!con_costo.is_empty()).then(|| con_costo.iter().sum())
    }

    /// Lo vendido sin saber lo que costó.
    fn sin_costo(&self, v: u32) -> i64 {
        let lineas = self.ventas[&v].0.lineas.iter();
        lineas
            .filter(|l| l.costo.is_none())
            .map(|l| l.importe)
            .sum()
    }
}

fn forma(kilo: bool) -> &'static str {
    if kilo { "kilo" } else { "unidad" }
}

// --- El mundo ---

/// Quien tiene un celular en la mano: su token, su celular y, si es vendedor, su nombre.
#[derive(Clone, Debug)]
struct Alguien {
    token: String,
    aparato: u32,
    nombre: Option<&'static str>,
}

struct Mundo {
    prueba: Prueba,
    app: Router,
    admin: String,
    /// Cuánto se hizo pasar: lo que el cuento va adelante del reloj de verdad.
    pasado: i64,
    cuaderno: Cuaderno,
}

impl Mundo {
    /// Una bodega en Negocio y en prueba, con su dueño, María, Luis y el mostrador. La leche costó 10 por
    /// S/ 38.00; lo demás no tiene costo. Da a los tres, cada uno en su celular.
    async fn nuevo(conexion: PgConnectOptions) -> (Self, [Alguien; 3]) {
        let prueba = Prueba::nueva(conexion);
        let admin = prueba.con_administrador().await;
        prueba.con_dueno(1).await;
        let bodega = bodega_id(1);
        for (n, celular, nombre) in [(2, MARIA, "María"), (3, LUIS, "Luis")] {
            prueba.vendedor(&bodega, celular).await;
            let suyo = format!(
                "UPDATE usuarios SET nombre = '{nombre}', id = '{}' WHERE celular = '{celular}'",
                vendedor_id(n)
            );
            prueba.sql(&suyo).await;
        }
        let mut cuaderno = Cuaderno::default();
        let antes = reloj() - 2 * DIA;
        for (n, (codigo, nombre, precio, hay)) in (1..).zip(MOSTRADOR) {
            prueba
                .producto(&bodega, &id(n), codigo, nombre, "unidad", precio)
                .await;
            prueba
                .mover(&bodega, &id(n), "correccion", "conteo", hay)
                .await;
            let puesto = cuaderno.sigue();
            let producto = Producto {
                precio,
                kilo: false,
                stock: hay,
                contado: (puesto, antes),
                a_mano: Vec::new(),
            };
            cuaderno.productos.insert(n, producto);
        }
        prueba.costo(&bodega, &id(LECHE), 3_800, 10).await;
        let puesto = cuaderno.sigue();
        let leche = cuaderno.productos.get_mut(&LECHE).unwrap();
        leche.a_mano.push((puesto, false, (3_800, 10)));
        prueba
            .sql(
                "UPDATE movimientos_stock SET en = now() - interval '2 days';
                 UPDATE bodegas SET creada_en = now() - interval '3 days',
                        prueba_hasta = (((now() AT TIME ZONE 'America/Lima')::date + 13)::timestamp
                                        AT TIME ZONE 'America/Lima')",
            )
            .await;
        let m = Self {
            app: prueba.servidor(CLAVE),
            admin,
            pasado: 0,
            cuaderno,
            prueba,
        };
        let dueno = m.entra(1, DUENO, None).await;
        let maria = m.entra(2, MARIA, Some("María")).await;
        let luis = m.entra(3, LUIS, Some("Luis")).await;
        (m, [dueno, maria, luis])
    }

    fn ahora(&self) -> i64 {
        reloj() + self.pasado
    }

    /// Pasa ese tiempo para todo lo guardado, menos los libros que no se tocan, lo del administrador y los
    /// plazos de pago. Lee el catálogo: una columna nueva entra sola.
    async fn pasa(&mut self, tiempo: i64) {
        let columnas = format!(
            "SELECT format('UPDATE %I SET ', c.table_name) || string_agg(format(
                        CASE c.udt_name
                             WHEN 'timestamptz' THEN '%1$I = %1$I - interval %2$L'
                             ELSE '%1$I = ARRAY(SELECT f - interval %2$L
                                                  FROM unnest(%1$I) WITH ORDINALITY u(f, n)
                                                 ORDER BY n)' END,
                        c.column_name, '{tiempo} milliseconds'), ', ')
               FROM information_schema.columns c
               JOIN information_schema.tables t USING (table_schema, table_name)
              WHERE table_schema = 'public' AND t.table_type = 'BASE TABLE'
                AND c.udt_name IN ('timestamptz', '_timestamptz')
                AND c.column_name NOT IN ('prueba_hasta', 'pago_hasta', 'solo_ver_desde')
                AND c.table_name NOT IN ('_sqlx_migrations', 'administradores', 'sesiones_admin',
                                         'bitacora', 'bitacora_admin', 'pagos_suscripcion')
              GROUP BY c.table_name ORDER BY c.table_name"
        );
        let cambios = self.prueba.filas(&columnas).await;
        assert!(cambios.len() >= 5, "{cambios:?}");
        self.prueba.sql_en_intentos(&cambios.join("; ")).await;
        self.pasado += tiempo;
    }

    /// El servidor visto desde ese celular, que tiene sus propios datos.
    fn desde(&self, aparato: u32) -> Router {
        desde(&self.app, &format!("198.51.100.{aparato}"))
    }

    /// Entra con [`PIN`] en ese celular.
    async fn entra(&self, aparato: u32, celular: &str, nombre: Option<&'static str>) -> Alguien {
        let r = entrar(&self.desde(aparato), celular, aparato, json!({})).await;
        Alguien {
            token: r.token(201),
            aparato,
            nombre,
        }
    }

    async fn pide(
        &self,
        quien: &Alguien,
        metodo: &str,
        ruta: &str,
        cuerpo: Option<Value>,
    ) -> Respuesta {
        let app = self.desde(quien.aparato);
        pedir(&app, metodo, ruta, Some(&quien.token), cuerpo).await
    }

    // Los pedidos de la spec 023. Nadie más los arma.

    async fn pide_completar(
        &self,
        quien: &Alguien,
        l: u32,
        pagado: i64,
        proveedor: Option<&str>,
    ) -> Respuesta {
        let ruta = format!("/v1/dueno/compras/{}/pagado", llegada_id(l));
        let mut cuerpo = json!({ "pagado": pagado });
        if let Some(proveedor) = proveedor {
            cuerpo["proveedor"] = json!(proveedor);
        }
        self.pide(quien, "PUT", &ruta, Some(cuerpo)).await
    }

    async fn pide_anular(&self, quien: &Alguien, l: u32) -> Respuesta {
        let ruta = format!("/v1/dueno/compras/{}/anulacion", llegada_id(l));
        self.pide(quien, "PUT", &ruta, Some(json!({}))).await
    }

    async fn quita(&self, dueno: &Alguien, n: u32) {
        let ruta = format!("/v1/dueno/vendedores/{}", vendedor_id(n));
        let r = self.pide(dueno, "DELETE", &ruta, None).await;
        assert_eq!(r.json(200)["estado"], "sin_acceso");
    }

    /// Le devuelve el acceso: puede entrar con su PIN de antes.
    async fn devuelve(&self, dueno: &Alguien, n: u32) {
        let ruta = format!("/v1/dueno/vendedores/{}/codigos-de-pin", vendedor_id(n));
        let cuerpo = json!({ "pin": PIN });
        let r = self.pide(dueno, "POST", &ruta, Some(cuerpo)).await;
        assert_eq!(r.json(201)["vendedor"]["estado"], "con_acceso");
    }

    /// Paga un mes en ese plan.
    async fn paga(&self, pago: u32, plan: &str) {
        let r = activar_un_mes(&self.app, &self.admin, (1, pago), plan).await;
        assert_eq!(r.json(200)["bodega"]["plan"], plan);
    }

    /// Llega mercadería: un vendedor dice solo cuánta; el dueño, también lo pagado y a quién.
    async fn llega(
        &mut self,
        quien: &Alguien,
        l: u32,
        (producto, cantidad): (u32, i64),
        (pagado, proveedor): (Option<i64>, Option<&'static str>),
    ) {
        let kilo = self.cuaderno.productos[&producto].kilo;
        let cuerpo = con(llegada(producto, cantidad), "se_vende_por", forma(kilo));
        let app = self.desde(quien.aparato);
        let r = if quien.nombre.is_some() {
            assert_eq!((pagado, proveedor), (None, None), "eso es del dueño");
            recibir(&app, &quien.token, l, cuerpo).await
        } else {
            let cuerpo = compra(cuerpo, pagado, proveedor);
            comprar(&app, &quien.token, l, cuerpo).await
        };
        r.json(201);
        let puesto = self.cuaderno.sigue();
        self.cuaderno.productos.get_mut(&producto).unwrap().stock += cantidad;
        let llegada = Llegada {
            producto,
            kilo,
            cantidad,
            puesto,
            pagado,
            proveedor,
            anoto: quien.nombre,
            anulada: None,
        };
        self.cuaderno.llegadas.insert(l, llegada);
    }

    /// Un vendedor manda otra vez una llegada suya: 200, y no nota qué hizo el dueño con ella.
    async fn repite(&self, quien: &Alguien, l: u32) {
        let suya = &self.cuaderno.llegadas[&l];
        assert_eq!(suya.anoto, quien.nombre);
        let cuerpo = llegada(suya.producto, suya.cantidad);
        let cuerpo = con(cuerpo, "se_vende_por", forma(suya.kilo));
        let r = recibir(&self.desde(quien.aparato), &quien.token, l, cuerpo).await;
        let stock = self.cuaderno.productos[&suya.producto].stock;
        assert_eq!(r.json(200)["stock"], stock, "la llegada {l}");
    }

    /// El dueño escribe lo que pagó por una llegada. Si no dice el proveedor queda sin él, aunque tuviera uno.
    /// Da el estado, que es el del cuaderno.
    async fn completa(
        &mut self,
        dueno: &Alguien,
        l: u32,
        pagado: i64,
        proveedor: Option<&'static str>,
    ) -> u16 {
        let r = self.pide_completar(dueno, l, pagado, proveedor).await;
        let suya = self.cuaderno.llegadas.get_mut(&l).unwrap();
        let caso = format!("la llegada {l}");
        let mismo_proveedor = proveedor == suya.proveedor;
        if suya.anulada.is_some() {
            assert_eq!(r.par(), COMPRA_ANULADA, "{caso}");
        } else if suya.pagado.is_none() {
            suya.pagado = Some(pagado);
            suya.proveedor = proveedor;
            assert_eq!(sin_dia(r.json(201)), self.cuaderno.compra(l), "{caso}");
        } else if suya.pagado == Some(pagado) && mismo_proveedor {
            assert_eq!(sin_dia(r.json(200)), self.cuaderno.compra(l), "{caso}");
        } else {
            assert_eq!(r.par(), COMPRA_YA_COMPLETADA, "{caso}");
        }
        r.estado
    }

    /// El dueño anula una compra. Da si se restó del stock y cuánto queda.
    async fn anula(&mut self, dueno: &Alguien, l: u32) -> (bool, i64) {
        let r = self.pide_anular(dueno, l).await;
        let (resto, primera) = self.cuaderno.anula(l);
        let cuerpo = r.json(if primera { 201 } else { 200 });
        let producto = self.cuaderno.llegadas[&l].producto;
        let stock = self.cuaderno.productos[&producto].stock;
        assert_eq!(cuerpo["resto"], resto, "la llegada {l}");
        assert_eq!(cuerpo["producto"]["id"], id(producto));
        assert_eq!(cuerpo["producto"]["stock"], stock, "la llegada {l}");
        (resto, stock)
    }

    /// Alguien cuenta, viendo lo que dice la app, y hay eso.
    async fn cuenta(&mut self, quien: &Alguien, c: u32, producto: u32, hay: i64) {
        let habia = self.cuaderno.productos[&producto].stock;
        let cuerpo = correccion(producto, habia, hay, Some("conteo"));
        let app = self.desde(quien.aparato);
        corregir(&app, &quien.token, c, cuerpo).await.json(201);
        let (puesto, ahora) = (self.cuaderno.sigue(), self.ahora());
        let p = self.cuaderno.productos.get_mut(&producto).unwrap();
        p.stock = hay;
        p.contado = (puesto, ahora);
    }

    /// Lo que se escribe en «Editar», viendo el producto como está.
    async fn como_esta(&self, quien: &Alguien, n: u32) -> Value {
        let lista = listar(&self.desde(quien.aparato), &quien.token).await;
        let lista = lista.json(200);
        let productos = lista["productos"].as_array().unwrap();
        let p = productos.iter().find(|p| p["id"] == id(n)).unwrap();
        json!({
            "codigo": p["codigo"], "nombre": p["nombre"], "se_vende_por": p["se_vende_por"],
            "precio": p["precio"], "edicion": p["edicion"],
        })
    }

    /// El dueño escribe en «Editar» lo que cuesta uno, viendo el costo de ahora.
    async fn escribe_el_costo(&mut self, dueno: &Alguien, n: u32, costo: i64) {
        let datos = self.como_esta(dueno, n).await;
        let visto = self.cuaderno.costo(n);
        let app = self.desde(dueno.aparato);
        let r = cambiar_costo(&app, &dueno.token, n, datos, costo, visto).await;
        r.json(200);
        let puesto = self.cuaderno.sigue();
        let p = self.cuaderno.productos.get_mut(&n).unwrap();
        assert!(!p.kilo, "por kilo sería lo de 1 000 g");
        p.a_mano.push((puesto, false, (costo, 1)));
    }

    /// Alguien pasa un producto a venderse por kilo, a ese precio: queda sin contar.
    async fn pasa_a_kilo(&mut self, quien: &Alguien, n: u32, precio: i64) {
        let datos = self.como_esta(quien, n).await;
        let datos = con(con(datos, "se_vende_por", "kilo"), "precio", precio);
        let app = self.desde(quien.aparato);
        let r = guardar(&app, &quien.token, &id(n), datos).await;
        assert_eq!(r.json(200)["stock"], 0);
        self.cuaderno.sigue();
        let p = self.cuaderno.productos.get_mut(&n).unwrap();
        (p.kilo, p.stock, p.precio) = (true, 0, precio);
    }

    /// Una venta hecha ahora en un celular sin señal, a los precios de hoy: producto y cantidad.
    fn guarda(&self, v: u32, lleva: &[(u32, i64)]) -> Venta {
        let (mut lineas, mut pedidas) = (Vec::new(), Vec::new());
        for &(producto, cantidad) in lleva {
            let Producto { precio, kilo, .. } = self.cuaderno.productos[&producto];
            let importe = if kilo {
                pedidas.push(por_peso(producto, cantidad, precio));
                cuesta(cantidad, (precio, 1_000))
            } else {
                pedidas.push(linea(producto, cantidad, precio));
                cantidad * precio
            };
            lineas.push(Linea {
                producto,
                cantidad,
                importe,
                costo: None,
            });
        }
        Venta {
            v,
            hecha: self.ahora(),
            lineas,
            pedidas,
        }
    }

    /// Envía una venta que hizo esa misma persona antes de que se cerrara su celular. `quitado` dice si le
    /// quitaron el acceso: entonces va marcada.
    async fn envia(&mut self, quien: &Alguien, venta: &Venta, quitado: bool) {
        let cuerpo = json!({
            "lineas": venta.pedidas, "pago": yape(), "total": venta.total(),
            "hora": venta.hecha - self.pasado, "reloj": reloj(),
        });
        let app = self.desde(quien.aparato);
        let r = vender(&app, &quien.token, venta.v, cuerpo).await;
        assert_eq!(r.json(201)["total"], venta.total(), "la venta {}", venta.v);
        self.cuaderno.vende(venta, quitado);
    }

    /// La hace y la envía.
    async fn vende(&mut self, quien: &Alguien, v: u32, lleva: &[(u32, i64)]) {
        let venta = self.guarda(v, lleva);
        self.envia(quien, &venta, false).await;
    }

    /// Lo que cuesta ahora, según la ruta del dueño, que es lo del cuaderno.
    async fn costo(&self, dueno: &Alguien, n: u32) -> Option<Costo> {
        let r = ver_con_costo(&self.desde(dueno.aparato), &dueno.token, n).await;
        let visto = r.json(200);
        let espera = self.cuaderno.costo(n);
        let dicho =
            espera.map(|(pagado, cantidad)| json!({ "pagado": pagado, "cantidad": cantidad }));
        assert_eq!(visto["costo"], json!(dicho), "el producto {n}");
        let p = &self.cuaderno.productos[&n];
        assert_eq!(visto["producto"]["stock"], p.stock, "el producto {n}");
        assert_eq!(visto["producto"]["precio"], p.precio, "el producto {n}");
        assert_eq!(visto["producto"]["se_vende_por"], forma(p.kilo));
        espera
    }

    /// La base está como el cuaderno: cada producto con su stock y su costo, las compras que ve el dueño y lo
    /// que costó cada línea vendida, con las marcas de cada venta.
    async fn cuadra(&self, dueno: &Alguien) {
        for n in LECHE..=JABON {
            self.costo(dueno, n).await;
        }
        self.cuadran_las_compras(dueno).await;
        let lineas = self
            .prueba
            .filas(
                "SELECT right(venta_id::text, 12)::int || '|' || right(producto_id::text, 12)::int || '|'
                        || importe || '|' || coalesce(costo::text, '-')
                   FROM venta_lineas ORDER BY venta_id, numero",
            )
            .await;
        let mut esperadas = Vec::new();
        for (v, (venta, marcas)) in &self.cuaderno.ventas {
            for l in &venta.lineas {
                let costo = l.costo.map_or("-".to_owned(), |costo| costo.to_string());
                esperadas.push(format!("{v}|{}|{}|{costo}", l.producto, l.importe));
            }
            let quedo = self.prueba.quedo(*v).await.unwrap();
            assert_eq!(quedo.marcas, *marcas, "la venta {v}");
        }
        assert_eq!(lineas, esperadas);
    }

    /// Las compras del mes, y las del anterior si la semana cayó entre dos.
    async fn cuadran_las_compras(&self, dueno: &Alguien) {
        let mut ruta = "/v1/dueno/compras".to_owned();
        let mut dichas = Vec::new();
        let mut suma = [0; 3];
        loop {
            let r = self.pide(dueno, "GET", &ruta, None).await.json(200);
            assert_eq!(r["hay_mas"], false);
            for (cifra, campo) in suma.iter_mut().zip(["compras", "pagado", "sin_monto"]) {
                *cifra += r["suma"][campo].as_i64().unwrap();
            }
            dichas.extend(r["compras"].as_array().unwrap().iter().cloned());
            let Some(anterior) = r["anterior"].as_str() else {
                break;
            };
            ruta = format!("/v1/dueno/compras?mes={anterior}");
        }
        let valen = self.cuaderno.compras();
        let esperadas: Vec<Value> = valen.iter().map(|l| self.cuaderno.compra(*l)).collect();
        let dichas: Vec<Value> = dichas.into_iter().map(sin_dia).collect();
        assert_eq!(dichas, esperadas);
        assert_eq!(suma, self.suma_de_compras());
    }

    /// Cuántas compras valen, cuánto se pagó y cuántas no lo dicen.
    fn suma_de_compras(&self) -> [i64; 3] {
        let valen = self.cuaderno.compras();
        let pagado = |l: &u32| self.cuaderno.llegadas[l].pagado;
        [
            i64::try_from(valen.len()).unwrap(),
            valen.iter().filter_map(pagado).sum(),
            i64::try_from(valen.iter().filter(|l| pagado(l).is_none()).count()).unwrap(),
        ]
    }

    /// Lo que hay de cada producto, según el cuaderno, que ya se comparó.
    fn hay(&self) -> Vec<i64> {
        self.cuaderno.productos.values().map(|p| p.stock).collect()
    }

    /// Lo que se ganó en cada venta, `venta: céntimos`, o `-` si no se sabe. También ya se comparó.
    fn ganancias(&self) -> Vec<String> {
        let cada = |v: &u32| {
            let gano = self.cuaderno.gano(*v);
            format!("{v}: {}", gano.map_or("-".to_owned(), |g| g.to_string()))
        };
        self.cuaderno.ventas.keys().map(cada).collect()
    }

    /// El resumen del dueño, sus tres periodos, contra el cuaderno. Da vendido, ganancia y sin costo de los 7
    /// días.
    async fn resumen(&self, dueno: &Alguien) -> (i64, i64, i64) {
        let r = self.pide(dueno, "GET", "/v1/dueno/resumen", None).await;
        let r = r.json(200);
        let dias = self
            .prueba
            .filas("SELECT right(id::text, 12)::int::text || '|' || dia FROM ventas")
            .await;
        for periodo in ["de_hoy", "de_7_dias", "del_mes"] {
            let desde = r["resumen"][periodo]["desde"].as_str().unwrap();
            let [mut cuantas, mut vendido, mut sin_costo] = [0; 3];
            let mut ganancia = None;
            for fila in &dias {
                let (v, dia) = fila.split_once('|').unwrap();
                let v: u32 = v.parse().unwrap();
                if dia < desde {
                    continue;
                }
                cuantas += 1;
                vendido += self.cuaderno.ventas[&v].0.total();
                sin_costo += self.cuaderno.sin_costo(v);
                if let Some(gano) = self.cuaderno.gano(v) {
                    ganancia = Some(ganancia.unwrap_or(0) + gano);
                }
            }
            if cuantas == 0 {
                ganancia = Some(0);
            }
            assert_eq!(
                r[periodo],
                json!({ "ganancia": ganancia, "sin_costo": sin_costo, "gastos": 0 }),
                "{periodo}"
            );
            assert_eq!(r["resumen"][periodo]["vendido"], vendido, "{periodo}");
        }
        (
            r["resumen"]["de_7_dias"]["vendido"].as_i64().unwrap(),
            r["de_7_dias"]["ganancia"].as_i64().unwrap(),
            r["de_7_dias"]["sin_costo"].as_i64().unwrap(),
        )
    }
}

fn vendedor_id(n: u32) -> String {
    format!("7e4de000-0000-4000-8000-{n:012}")
}

/// Una compra sin su día, que depende de cuándo se corre. Lo que no viaja vale como vacío.
fn sin_dia(mut compra: Value) -> Value {
    assert_eq!(compra["dia"].as_str().unwrap().len(), 10);
    compra.as_object_mut().unwrap().remove("dia");
    for campo in ["pagado", "proveedor", "anoto"] {
        compra[campo] = compra[campo].take();
    }
    compra
}

// --- Una semana de mercadería ---

/// Seis días. María y Luis anotan lo que llega y venden, también sin señal; el dueño completa lo pagado, a
/// veces tarde, y anula lo que está mal. El costo de cada venta es el que valía cuando llegó, y lo que alguien
/// contó no se vuelve a restar.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn una_semana_de_mercaderia(_: PgPoolOptions, conexion: PgConnectOptions) {
    const NADA: (Option<i64>, Option<&str>) = (None, None);
    let (mut m, [dueno, maria, luis]) = Mundo::nuevo(conexion).await;

    // El primer día. María recibe leche, y se sigue ganando con el costo de antes: 9.00 − 7.60.
    m.pasa(HORA).await;
    m.llega(&maria, 1, (LECHE, 10), NADA).await;
    m.vende(&maria, 1, &[(LECHE, 2)]).await;
    assert_eq!(m.costo(&dueno, LECHE).await, Some((3_800, 10)));
    // Luis se queda sin señal con 3 leches vendidas. Llegan antes de que él vuelva los S/ 42.00: 13.50 − 12.60.
    let de_luis_1 = m.guarda(2, &[(LECHE, 3)]);
    m.pasa(2 * HORA).await;
    assert_eq!(m.completa(&dueno, 1, 4_200, None).await, 201);
    assert_eq!(m.costo(&dueno, LECHE).await, Some((4_200, 10)));
    m.envia(&luis, &de_luis_1, false).await;
    m.repite(&maria, 1).await;
    m.cuadra(&dueno).await;

    // CO-08 con arroz: había 0, se venden 2 y queda −2; llegan 10 y quedan 8; se anula y vuelve a −2.
    m.vende(&luis, 3, &[(ARROZ, 2)]).await;
    assert_eq!(m.hay(), [15, 46, -2, 0]);
    m.llega(&maria, 2, (ARROZ, 10), NADA).await;
    assert_eq!(m.hay()[2], 8);
    assert_eq!(m.completa(&dueno, 2, 4_000, Some(MOLINO)).await, 201);
    assert_eq!(m.costo(&dueno, ARROZ).await, Some((4_000, 10)));
    assert_eq!(m.anula(&dueno, 2).await, (true, -2));
    assert_eq!(m.costo(&dueno, ARROZ).await, None);
    // Otra vez, y completarla, no cambia nada. María la manda de nuevo y no se entera.
    assert_eq!(m.anula(&dueno, 2).await, (true, -2));
    assert_eq!(m.completa(&dueno, 2, 4_000, Some(MOLINO)).await, 409);
    m.repite(&maria, 2).await;
    m.vende(&maria, 4, &[(ARROZ, 1)]).await;
    m.cuadra(&dueno).await;

    // El segundo. El dueño anota los panes dos veces, la segunda más caros. Mientras no se da cuenta, 5 panes
    // cuestan 1.20. Luis cuenta, y después el dueño anula la repetida: lo contado queda.
    m.pasa(DIA).await;
    m.llega(&dueno, 3, (PAN, 50), (Some(1_000), Some(MOLINO)))
        .await;
    m.vende(&maria, 5, &[(PAN, 10)]).await;
    m.llega(&dueno, 4, (PAN, 50), (Some(1_200), None)).await;
    m.vende(&maria, 6, &[(PAN, 5)]).await;
    assert_eq!(m.hay()[1], 131);
    let de_luis_2 = m.guarda(7, &[(PAN, 4), (LECHE, 1)]);
    m.pasa(HORA).await;
    m.cuenta(&luis, 1, PAN, 80).await;
    assert_eq!(m.costo(&dueno, PAN).await, Some((1_200, 50)));
    assert_eq!(m.anula(&dueno, 4).await, (false, 80));
    assert_eq!(m.costo(&dueno, PAN).await, Some((1_000, 50)));
    // Lo que Luis vendió antes de contar llega recién: 1.20 − 0.80 y 4.50 − 4.20. Va marcado.
    m.envia(&luis, &de_luis_2, false).await;
    assert_eq!(m.hay(), [14, 76, -3, 0]);
    m.cuadra(&dueno).await;

    // El cuarto. Tres leches seguidas: la de María, en medio, se completa al final y no manda. Al anular la
    // última sí, y al anular la suya vuelve la primera.
    m.pasa(2 * DIA).await;
    m.llega(&dueno, 5, (LECHE, 10), (Some(4_000), Some(DISTRIBUIDORA)))
        .await;
    m.llega(&maria, 6, (LECHE, 10), NADA).await;
    m.llega(&dueno, 7, (LECHE, 10), (Some(4_100), None)).await;
    assert_eq!(m.completa(&dueno, 6, 4_500, Some(DISTRIBUIDORA)).await, 201);
    // Repetirlo igual vale; sin decir el proveedor ya no es lo mismo.
    assert_eq!(m.completa(&dueno, 6, 4_500, Some(DISTRIBUIDORA)).await, 200);
    assert_eq!(m.completa(&dueno, 6, 4_500, None).await, 409);
    assert_eq!(m.costo(&dueno, LECHE).await, Some((4_100, 10)));
    assert_eq!(m.anula(&dueno, 7).await, (true, 34));
    assert_eq!(m.costo(&dueno, LECHE).await, Some((4_500, 10)));
    m.vende(&luis, 8, &[(LECHE, 2)]).await;
    assert_eq!(m.anula(&dueno, 6).await, (true, 22));
    m.vende(&luis, 9, &[(LECHE, 1)]).await;
    assert_eq!(m.costo(&dueno, LECHE).await, Some((4_000, 10)));
    m.cuadra(&dueno).await;
    // El dueño escribe S/ 3.90 después de que llegó otra de María: completarla no lo cambia, ni anularla.
    m.llega(&maria, 8, (LECHE, 10), NADA).await;
    m.escribe_el_costo(&dueno, LECHE, 390).await;
    assert_eq!(m.completa(&dueno, 8, 4_200, None).await, 201);
    assert_eq!(m.costo(&dueno, LECHE).await, Some((390, 1)));
    m.vende(&maria, 10, &[(LECHE, 1), (ARROZ, 1)]).await;
    m.cuadra(&dueno).await;

    // El sexto. Doce jabones del dueño que no decían cuánto. Se completan una vez: repetir vale, cambiar no.
    // Al completarlos no dice a quién se los compró, y la compra se queda sin proveedor.
    m.pasa(DIA + 20 * HORA).await;
    m.llega(&dueno, 9, (JABON, 12), (None, Some(DISTRIBUIDORA)))
        .await;
    m.vende(&maria, 11, &[(JABON, 2)]).await;
    assert_eq!(m.suma_de_compras(), [5, 13_400, 1]);
    assert_eq!(m.completa(&dueno, 9, 1_000, None).await, 201);
    assert_eq!(m.completa(&dueno, 9, 1_000, None).await, 200);
    assert_eq!(m.completa(&dueno, 9, 1_000, Some(DISTRIBUIDORA)).await, 409);
    assert_eq!(m.completa(&dueno, 9, 1_100, None).await, 409);
    assert_eq!(m.completa(&dueno, 9, 1_000, Some(MOLINO)).await, 409);
    // Tres juntos cuestan 2.50, y uno, 0.83.
    m.vende(&luis, 12, &[(JABON, 3)]).await;
    m.vende(&luis, 13, &[(JABON, 1)]).await;
    for l in [1, 2, 6, 8] {
        m.repite(&maria, l).await;
    }
    m.cuadra(&dueno).await;

    // Leche: 10 + 10 − 2 − 3 − 1 + 10 − 2 − 1 + 10 − 1. Pan: 80 − 4. Arroz: −2 − 1 − 1. Jabón: 12 − 2 − 3 − 1.
    assert_eq!(m.hay(), [30, 76, -4, 6]);
    // Valen la 1, 3, 5, 8 y 9: 42.00 + 10.00 + 40.00 + 42.00 + 10.00.
    assert_eq!(m.suma_de_compras(), [5, 14_400, 0]);
    assert_eq!(
        m.ganancias(),
        [
            "1: 140", "2: 90", "3: -", "4: -", "5: 100", "6: 30", "7: 70", "8: 0", "9: 50",
            "10: 60", "11: -", "12: 50", "13: 17",
        ]
    );
    // Vendido: 9.00 + 13.50 + 11.20 + 5.60 + 3.00 + 1.50 + 5.70 + 9.00 + 4.50 + 10.10 + 2.00 + 3.00 + 1.00.
    // Sin costo, los arroces y los dos primeros jabones: 11.20 + 5.60 + 5.60 + 2.00.
    assert_eq!(m.resumen(&dueno).await, (7_910, 607, 2_440));
}

// --- La mercadería de quien se fue ---

/// Cinco días. María anota mercadería, le quitan el acceso y vuelve; Luis pasa el pan a kilo y pierde el suyo
/// al bajar de plan. El dueño completa y anula lo de los dos, también en Básico, y cada compra sigue diciendo
/// quién la anotó.
#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn la_mercaderia_de_quien_se_fue(_: PgPoolOptions, conexion: PgConnectOptions) {
    const NADA: (Option<i64>, Option<&str>) = (None, None);
    let (mut m, [dueno, maria, luis]) = Mundo::nuevo(conexion).await;
    m.pasa(DIA).await;
    m.llega(&maria, 21, (PAN, 40), NADA).await;
    m.llega(&maria, 22, (LECHE, 10), NADA).await;
    m.llega(&luis, 23, (JABON, 12), NADA).await;
    m.vende(&luis, 21, &[(PAN, 6), (JABON, 5)]).await;
    m.cuadra(&dueno).await;
    assert_eq!(m.suma_de_compras(), [3, 0, 3]);

    // Lo del dueño no es para ellos, y no se guarda nada.
    let antes = m.prueba.compras().await;
    for quien in [&maria, &luis] {
        let r = m.pide_completar(quien, 22, 1, None).await;
        assert_eq!(r.par(), SOLO_DUENO);
        assert_eq!(m.pide_anular(quien, 23).await.par(), SOLO_DUENO);
    }
    // María se queda sin señal con 2 leches vendidas, y le quitan el acceso.
    let de_maria = m.guarda(22, &[(LECHE, 2)]);
    m.pasa(HORA).await;
    // El dueño completa los panes de María; la ganancia de los 6 de antes no cambia, porque no se sabía.
    assert_eq!(m.completa(&dueno, 21, 1_200, None).await, 201);
    assert_eq!(m.costo(&dueno, PAN).await, Some((1_200, 40)));
    m.vende(&luis, 23, &[(PAN, 4)]).await;
    m.quita(&dueno, 2).await;
    let r = recibir(&m.desde(2), &maria.token, 24, llegada(LECHE, 99)).await;
    assert_eq!(r.par(), RETIRADO);
    assert_eq!(m.pide_anular(&maria, 22).await.par(), RETIRADO);
    assert_eq!(antes.len(), 0);
    m.cuadra(&dueno).await;

    // Al día siguiente Luis pasa el pan a kilo. Llegan 5 kilos por S/ 15.00: 1 kilo a S/ 3.50 gana 0.50.
    // Anular los panes por unidad ya no mueve nada, ni el stock ni el costo del kilo.
    m.pasa(DIA).await;
    m.pasa_a_kilo(&luis, PAN, 350).await;
    assert_eq!(m.costo(&dueno, PAN).await, None);
    m.llega(&dueno, 25, (PAN, 5_000), (Some(1_500), Some(MOLINO)))
        .await;
    m.vende(&luis, 24, &[(PAN, 1_000)]).await;
    assert_eq!(m.anula(&dueno, 21).await, (false, 4_000));
    assert_eq!(m.costo(&dueno, PAN).await, Some((1_500, 5_000)));
    m.cuadra(&dueno).await;
    // Luis vende sin señal, y la bodega baja a Básico: se queda afuera.
    let de_luis = m.guarda(25, &[(LECHE, 3), (JABON, 1)]);
    m.pasa(HORA).await;
    m.paga(1, "basico").await;
    let r = recibir(&m.desde(3), &luis.token, 26, llegada(LECHE, 99)).await;
    assert_eq!(r.par(), SIN_VENDEDORES);

    // En Básico el dueño completa la leche de María, a S/ 4.00. Lo que llega después gana con ese costo: lo de
    // Luis, sin marca, y lo de María, con ella. El jabón se completa y se anula antes de que llegue lo de Luis.
    assert_eq!(
        m.completa(&dueno, 22, 4_000, Some(DISTRIBUIDORA)).await,
        201
    );
    assert_eq!(m.completa(&dueno, 23, 600, None).await, 201);
    m.vende(&dueno, 26, &[(JABON, 1)]).await;
    assert_eq!(m.anula(&dueno, 23).await, (true, -6));
    m.envia(&luis, &de_luis, false).await;
    m.envia(&maria, &de_maria, true).await;
    m.cuadra(&dueno).await;

    // De vuelta en Negocio, vuelven los dos con su PIN de antes. Repiten sus llegadas y no notan nada. El
    // código de Luis no hace falta usarlo.
    m.pasa(DIA).await;
    m.paga(2, "negocio").await;
    m.devuelve(&dueno, 2).await;
    m.devuelve(&dueno, 3).await;
    let maria = m.entra(2, MARIA, Some("María")).await;
    let luis = m.entra(3, LUIS, Some("Luis")).await;
    m.repite(&maria, 21).await;
    m.repite(&maria, 22).await;
    m.repite(&luis, 23).await;
    // Luis anota otra vez los jabones, bien contados, y el dueño escribe lo que costaron.
    m.llega(&luis, 27, (JABON, 10), NADA).await;
    m.vende(&maria, 27, &[(JABON, 2)]).await;
    m.pasa(HORA).await;
    assert_eq!(m.completa(&dueno, 27, 700, None).await, 201);
    m.vende(&maria, 28, &[(JABON, 3), (LECHE, 1)]).await;
    m.cuadra(&dueno).await;

    // Leche: 10 + 10 − 3 − 2 − 1. Pan: 5 000 g − 1 000 g. Jabón: 12 − 5 − 1 − 12 − 1 + 10 − 2 − 3.
    assert_eq!(m.hay(), [14, 4_000, 0, -2]);
    // Valen la 22, la 25 y la 27: 40.00 + 15.00 + 7.00.
    assert_eq!(m.suma_de_compras(), [3, 6_200, 0]);
    assert_eq!(m.cuaderno.compra(22)["anoto"], "María");
    assert_eq!(m.cuaderno.compra(27)["anoto"], "Luis");
    // La 23: 1.20 − 1.20. La 24: 3.50 − 3.00. La 25: 13.50 − 12.00. La 26: 1.00 − 0.50. La 22: 9.00 − 8.00.
    // La 28: 3.00 − 2.10 y 4.50 − 4.00.
    assert_eq!(
        m.ganancias(),
        [
            "21: -", "22: 100", "23: 0", "24: 50", "25: 150", "26: 50", "27: -", "28: 140"
        ]
    );
    // Vendido: 6.80 + 9.00 + 1.20 + 3.50 + 14.50 + 1.00 + 2.00 + 7.50. Sin costo: la 21 entera, el jabón de
    // la 25 y los dos de la 27: 6.80 + 1.00 + 2.00.
    assert_eq!(m.resumen(&dueno).await, (4_550, 490, 980));
}
