//! Spec 023, CA-19 a CA-23: 200 bodegas al azar, de 60 pasos, con llegadas del dueño y de una vendedora,
//! ventas, ventas anuladas, conteos, costos escritos a mano, lo pagado que se completa y compras que se anulan.
//! El stock, el costo de cada producto, el de cada venta, lo que responde cada pedido y la lista dan lo mismo
//! que una segunda implementación, escrita aquí desde `valores.md` y sin mirar la base. En cuatro pruebas de
//! 50, para que corran a la vez.
//!
//! Aquí nadie cambia de forma: eso está en `base_compras.rs`.
#![allow(clippy::unwrap_used, clippy::expect_used)]

mod comun;

use comun::compras::{anular_compra, completar};
use comun::hechas::{anulada, dia};
use comun::productos::{LECHE, PAN, Pedido, bajar, creado, guardar};
use comun::resumen::unidades;
use comun::stock::{Cuenta, Llego, corregir, costo_de_ahora, recibir};
use comun::ventas::{PAPA, YAPE, peso, vendida, venta};
use comun::{Prueba, preparar};
use datos::{
    Completada, CompraAnulada, CompraHecha, ComprasDelMes, Guardado, Motivo, Movido, Quien,
};
use dominio::Dinero;
use dominio::dia::Mes;
use sqlx::postgres::{PgConnectOptions, PgPoolOptions};
use uuid::Uuid;

const PASOS: u32 = 60;
const PRODUCTOS: [Pedido; 3] = [LECHE, PAN, PAPA];
const PROVEEDORES: [&str; 2] = ["Distribuidora inventada", "Molino inventado"];
const MOTIVOS: [Motivo; 5] = [
    Motivo::Conteo,
    Motivo::SeMalogro,
    Motivo::SePerdio,
    Motivo::UsoPropio,
    Motivo::MalAnotado,
];
/// El nombre de la vendedora, en todas las bodegas.
const ROSA: &str = "Rosa";
/// Todas las llegadas se anotan este día: así la lista no depende de cuándo corre la prueba.
const EL_DIA: &str = "2026-12-22";

/// Generador SplitMix64: la misma semilla da siempre las mismas bodegas.
struct Azar(u64);

impl Azar {
    fn entre(&mut self, minimo: i64, maximo: i64) -> i64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        minimo + (z % (maximo - minimo + 1).unsigned_abs()).cast_signed()
    }

    fn cual(&mut self, cuantos: usize) -> usize {
        usize::try_from(self.entre(0, i64::try_from(cuantos).unwrap() - 1)).unwrap()
    }

    fn por_ciento(&mut self, cuanto: i64) -> bool {
        self.entre(0, 99) < cuanto
    }

    fn proveedor(&mut self) -> Option<&'static str> {
        self.por_ciento(50).then(|| PROVEEDORES[self.cual(2)])
    }
}

// --- La segunda implementación ---

/// Lo que le pasó a un producto, en orden. El stock y el costo se sacan siempre de aquí, desde el principio.
#[derive(Clone, Copy, Debug)]
enum Paso {
    /// La llegada, por su número en [`Libreta::llegadas`].
    Llega(usize),
    /// Se contó, y dijeron cuánto hay.
    Cuenta(i64),
    /// Salieron, o volvieron si es menos.
    Sale(i64),
    /// El dueño escribió cuánto cuesta uno, o un kilo: lo pagado y por cuántos.
    Escribe(i64, i64),
}

#[derive(Clone, Debug)]
struct DeLlegada {
    id: u128,
    producto: usize,
    cantidad: i64,
    pagado: Option<i64>,
    proveedor: Option<&'static str>,
    la_anoto_rosa: bool,
    /// Si se restó, cuando se anuló.
    anulada: Option<bool>,
}

#[derive(Default)]
struct Libreta {
    llegadas: Vec<DeLlegada>,
    pasos: [Vec<Paso>; 3],
}

impl Libreta {
    /// Cuánto hay: se empieza de nuevo en cada conteo. Una compra anulada nunca llegó, si después nadie contó;
    /// si contaron, ya dijeron cuánto hay. Si nadie lo contó y estaba bajo cero, lo que llega es todo lo que hay.
    fn stock(&self, producto: usize) -> i64 {
        let mut hay = 0;
        let mut contado = false;
        for paso in &self.pasos[producto] {
            match *paso {
                Paso::Cuenta(cuantos) => (hay, contado) = (cuantos, true),
                Paso::Sale(cuantos) => hay -= cuantos,
                Paso::Llega(n) => {
                    if !contado && hay < 0 {
                        hay = 0;
                    }
                    contado = true;
                    if self.llegadas[n].anulada != Some(true) {
                        hay += self.llegadas[n].cantidad;
                    }
                }
                Paso::Escribe(..) => {}
            }
        }
        hay
    }

    /// Lo último que se sabe que se pagó: lo escrito, o una compra que vale y dice cuánto.
    fn costo(&self, producto: usize) -> Option<(i64, i64)> {
        let mut al_reves = self.pasos[producto].iter().rev();
        al_reves.find_map(|paso| match *paso {
            Paso::Escribe(pagado, cantidad) => Some((pagado, cantidad)),
            Paso::Llega(n) => {
                let llegada = &self.llegadas[n];
                let pagado = llegada.pagado.filter(|_| llegada.anulada.is_none())?;
                Some((pagado, llegada.cantidad))
            }
            Paso::Cuenta(_) | Paso::Sale(_) => None,
        })
    }

    /// Alguien contó ese producto después de esa llegada.
    fn contaron_despues(&self, n: usize) -> bool {
        let pasos = &self.pasos[self.llegadas[n].producto];
        let llego = |p: &Paso| matches!(p, Paso::Llega(m) if *m == n);
        let desde = pasos.iter().position(llego).unwrap();
        pasos[desde..].iter().any(|p| matches!(p, Paso::Cuenta(_)))
    }

    /// Como sale en la lista, si no está anulada.
    fn en_la_lista(&self, n: usize) -> CompraHecha {
        let llegada = &self.llegadas[n];
        let producto = PRODUCTOS[llegada.producto];
        CompraHecha {
            id: Uuid::from_u128(llegada.id),
            producto: Uuid::from_u128(producto.id),
            nombre: producto.nombre.to_owned(),
            por_kilo: producto.por_kilo,
            cantidad: llegada.cantidad,
            pagado: llegada.pagado.map(Dinero::centimos),
            proveedor: llegada.proveedor.map(str::to_owned),
            dia: EL_DIA.to_owned(),
            anoto: llegada.la_anoto_rosa.then(|| ROSA.to_owned()),
        }
    }

    /// La lista entera, cuántas son, cuánto suman, cuántas no lo dicen, y que no falta otra página.
    fn lista(&self) -> (Vec<CompraHecha>, [i64; 3], bool) {
        let valen: Vec<usize> = (0..self.llegadas.len())
            .rev()
            .filter(|n| self.llegadas[*n].anulada.is_none())
            .collect();
        let mut suma = [0; 3];
        for n in &valen {
            suma[0] += 1;
            match self.llegadas[*n].pagado {
                Some(pagado) => suma[1] += pagado,
                None => suma[2] += 1,
            }
        }
        let lista = valen.into_iter().map(|n| self.en_la_lista(n)).collect();
        (lista, suma, false)
    }
}

/// Lo que cuesta vender `cantidad`, al céntimo más cercano y la mitad sube: sin `dominio`.
fn costo_de(cantidad: i64, (pagado, llegaron): (i64, i64)) -> i64 {
    (2 * cantidad * pagado + llegaron) / (2 * llegaron)
}

/// Lo que hay que ver pasar, para saber que el azar llegó a lo que importa.
const TIENE_QUE_HABER: [&str; 9] = [
    "completada",
    "completada sin cambiar el costo de hoy",
    "anulada que se restó",
    "anulada que no",
    "volvió otro costo",
    "quedó sin costo",
    "anulada y quedó bajo cero",
    "repetida",
    "rechazada",
];

#[derive(Default)]
struct Hubo(std::collections::BTreeMap<&'static str, usize>);

impl Hubo {
    fn si(&mut self, paso: bool, que: &'static str) {
        *self.0.entry(que).or_default() += usize::from(paso);
    }
}

// --- Las bodegas ---

struct Bodega<'a> {
    prueba: &'a Prueba,
    dueno: Quien,
    rosa: Quien,
    libreta: Libreta,
    /// `(id, producto, cantidad)` de las ventas que valen.
    ventas: Vec<(u128, usize, i64)>,
    /// Lo que costó cada venta, también las anuladas.
    costaron: Vec<Option<i64>>,
}

impl Bodega<'_> {
    fn pedido(&self, n: usize) -> Llego {
        let llegada = &self.libreta.llegadas[n];
        let producto = PRODUCTOS[llegada.producto];
        Llego {
            id: llegada.id,
            producto: producto.id,
            por_kilo: producto.por_kilo,
            cantidad: llegada.cantidad,
            precio: None,
            compra: None,
        }
    }

    async fn llega(&mut self, azar: &mut Azar, id: u128) {
        let de_rosa = azar.por_ciento(50);
        let sin_monto = de_rosa || azar.por_ciento(30);
        let n = self.libreta.llegadas.len();
        let producto = azar.cual(PRODUCTOS.len());
        self.libreta.llegadas.push(DeLlegada {
            id,
            producto,
            cantidad: azar.entre(1, 60),
            pagado: (!sin_monto).then(|| azar.entre(1, 9_000)),
            proveedor: if de_rosa { None } else { azar.proveedor() },
            la_anoto_rosa: de_rosa,
            anulada: None,
        });
        self.libreta.pasos[producto].push(Paso::Llega(n));
        let llegada = &self.libreta.llegadas[n];
        let compra = (!de_rosa).then_some((llegada.pagado, llegada.proveedor));
        let pedido = Llego {
            compra,
            ..self.pedido(n)
        };
        let quien = if de_rosa { self.rosa } else { self.dueno };
        match recibir(&self.prueba.base, quien, pedido).await {
            Movido::Nuevo(quedo) => assert_eq!(quedo.stock, self.libreta.stock(producto)),
            sale => panic!("recibir: {sale:?}"),
        }
        let en_su_dia = format!(
            "UPDATE movimientos_stock SET en = timestamptz '{EL_DIA} 09:00:00-05'
              WHERE bodega_id = '{}' AND tipo = 'llegada'",
            self.dueno.bodega
        );
        self.prueba.sql(&en_su_dia).await;
    }

    async fn vende(&mut self, azar: &mut Azar, id: u128) {
        let producto = azar.cual(PRODUCTOS.len());
        // Desde 2: un gramo de papa no llega a un céntimo.
        let (pedido, cantidad) = (PRODUCTOS[producto], azar.entre(2, 40));
        let costo = self.libreta.costo(producto);
        self.libreta.pasos[producto].push(Paso::Sale(cantidad));
        let linea = if pedido.por_kilo {
            let importe = (cantidad * pedido.precio + 500) / 1000;
            peso(pedido.id, cantidad, pedido.precio, importe)
        } else {
            unidades(pedido, cantidad, pedido.precio)
        };
        let quedo = vendida(&self.prueba.base, self.rosa, &venta(id, &[linea], YAPE)).await;
        assert_eq!(quedo[0].stock, self.libreta.stock(producto), "vender");
        self.ventas.push((id, producto, cantidad));
        self.costaron
            .push(costo.map(|costo| costo_de(cantidad, costo)));
    }

    async fn anula_una_venta(&mut self, azar: &mut Azar) {
        if self.ventas.is_empty() {
            return;
        }
        let cual = azar.cual(self.ventas.len());
        let (id, producto, cantidad) = self.ventas.swap_remove(cual);
        self.libreta.pasos[producto].push(Paso::Sale(-cantidad));
        let (_, quedo) = anulada(&self.prueba.base, self.rosa, id).await;
        let stock = self.libreta.stock(producto);
        assert_eq!(quedo[0].stock, stock, "anular una venta");
    }

    async fn cuenta(&mut self, azar: &mut Azar, id: u128) {
        let producto = azar.cual(PRODUCTOS.len());
        let hay = azar.entre(0, 80);
        let cuenta = Cuenta {
            id,
            producto: PRODUCTOS[producto].id,
            por_kilo: PRODUCTOS[producto].por_kilo,
            habia: self.libreta.stock(producto),
            hay,
            motivo: MOTIVOS[azar.cual(MOTIVOS.len())],
        };
        self.libreta.pasos[producto].push(Paso::Cuenta(hay));
        match corregir(&self.prueba.base, self.rosa, cuenta).await {
            Movido::Nuevo(quedo) => assert_eq!(quedo.stock, hay),
            sale => panic!("contar: {sale:?}"),
        }
    }

    async fn escribe(&mut self, azar: &mut Azar) {
        let producto = azar.cual(PRODUCTOS.len());
        let costo = azar.entre(1, 900);
        let uno = if PRODUCTOS[producto].por_kilo {
            1000
        } else {
            1
        };
        let visto = self.libreta.costo(producto);
        // Escribir el que ya se ve no agrega otro.
        if visto.is_some_and(|visto| costo_de(uno, visto) == costo) {
            return;
        }
        self.libreta.pasos[producto].push(Paso::Escribe(costo, uno));
        let escrito = Pedido {
            costo: Some(costo),
            costo_visto: visto,
            // Cambiar solo el costo no la sube.
            edicion: Some(1),
            ..PRODUCTOS[producto]
        };
        let sale = guardar(&self.prueba.base, self.dueno, escrito).await;
        assert!(matches!(sale, Guardado::Editado(_)), "{sale:?}");
    }

    async fn completa(&mut self, azar: &mut Azar, n: usize, hubo: &mut Hubo) {
        let antes = self.libreta.llegadas[n].clone();
        let habia = self.libreta.costo(antes.producto);
        // La mitad de las veces, lo mismo que ya dice.
        let el_mismo = antes.pagado.filter(|_| azar.por_ciento(50));
        let pagado = el_mismo.unwrap_or_else(|| azar.entre(1, 9_000));
        let proveedor = azar.proveedor();
        let igual =
            antes.pagado == Some(pagado) && (proveedor.is_none() || proveedor == antes.proveedor);
        if antes.anulada.is_none() && antes.pagado.is_none() {
            let llegada = &mut self.libreta.llegadas[n];
            llegada.pagado = Some(pagado);
            // Sin decirlo queda sin proveedor, aunque antes tuviera uno.
            llegada.proveedor = proveedor;
        }
        let como_esta = self.libreta.en_la_lista(n);
        let esperado = match (antes.anulada, antes.pagado) {
            (Some(_), _) => Completada::Anulada,
            (None, None) => Completada::Ahora(como_esta),
            (None, Some(_)) if igual => Completada::Antes(como_esta),
            (None, Some(_)) => Completada::ConOtrosDatos,
        };
        let base = &self.prueba.base;
        let sale = completar(base, self.dueno, antes.id, pagado, proveedor).await;
        assert_eq!(sale, esperado);
        let sigue_igual = self.libreta.costo(antes.producto) == habia;
        match sale {
            Completada::Ahora(_) => {
                hubo.si(true, "completada");
                hubo.si(sigue_igual, "completada sin cambiar el costo de hoy");
            }
            Completada::Antes(_) => hubo.si(true, "repetida"),
            _ => hubo.si(true, "rechazada"),
        }
    }

    async fn anula(&mut self, n: usize, hubo: &mut Hubo) {
        let antes = self.libreta.llegadas[n].clone();
        let habia = self.libreta.costo(antes.producto);
        let resta = antes
            .anulada
            .unwrap_or_else(|| !self.libreta.contaron_despues(n));
        self.libreta.llegadas[n].anulada = Some(resta);
        let queda = self.libreta.stock(antes.producto);
        let sale = anular_compra(&self.prueba.base, self.dueno, antes.id).await;
        match (sale, antes.anulada) {
            (CompraAnulada::Ahora { producto, resto }, None)
            | (CompraAnulada::Antes { producto, resto }, Some(_)) => {
                assert_eq!((producto.stock, resto), (queda, resta), "{antes:?}");
            }
            (sale, _) => panic!("{antes:?}: {sale:?}"),
        }
        if antes.anulada.is_some() {
            hubo.si(true, "repetida");
            return;
        }
        let costo = self.libreta.costo(antes.producto);
        hubo.si(costo != habia && costo.is_some(), "volvió otro costo");
        hubo.si(costo != habia && costo.is_none(), "quedó sin costo");
        hubo.si(resta, "anulada que se restó");
        hubo.si(!resta, "anulada que no");
        hubo.si(resta && queda < 0, "anulada y quedó bajo cero");
    }

    /// La repite Rosa por la ruta de todos, o el dueño por la suya sin decir nada: es la misma.
    async fn repite(&mut self, azar: &mut Azar, n: usize, hubo: &mut Hubo) {
        let (quien, compra) = if azar.por_ciento(50) {
            (self.rosa, None)
        } else {
            (self.dueno, Some((None, None)))
        };
        let pedido = Llego {
            compra,
            ..self.pedido(n)
        };
        let queda = self.libreta.stock(self.libreta.llegadas[n].producto);
        match recibir(&self.prueba.base, quien, pedido).await {
            Movido::Repetido(producto) => assert_eq!(producto.stock, queda),
            sale => panic!("repetir: {sale:?}"),
        }
        hubo.si(true, "repetida");
    }

    /// Todo lo que se ve, contra la libreta.
    async fn como_esta(&self, caso: &str) {
        let (prueba, bodega) = (self.prueba, self.dueno.bodega);
        let (productos, _) = bajar(&prueba.base, bodega, 0).await;
        for (n, pedido) in PRODUCTOS.iter().enumerate() {
            let id = Uuid::from_u128(pedido.id);
            let stock = productos.iter().find(|p| p.id == id).unwrap().stock;
            let costo = costo_de_ahora(&prueba.base, bodega, pedido.id).await;
            assert_eq!(
                (stock, costo),
                (self.libreta.stock(n), self.libreta.costo(n)),
                "{caso}: {}",
                pedido.nombre
            );
        }
        let mut lectura = prueba.base.leer(bodega).await.unwrap();
        let mes = Mes {
            anio: 2026,
            mes: 12,
        };
        let vista = lectura.compras_del_mes(dia(EL_DIA), mes, None).await;
        drop(lectura);
        let ComprasDelMes {
            suma,
            compras,
            hay_mas,
            ..
        } = vista.unwrap().unwrap();
        let suma = [suma.compras, suma.pagado.en_centimos(), suma.sin_monto];
        assert_eq!((compras, suma, hay_mas), self.libreta.lista(), "{caso}");
        // Lo que costó cada venta es lo que se sabía al venderla: ni completar ni anular lo cambian.
        let costaron = "coalesce((SELECT l.costo::text FROM venta_lineas l
                                   WHERE l.bodega_id = v.bodega_id AND l.venta_id = v.id), '-')";
        let costaron = prueba.de_las_ventas(bodega, costaron).await;
        let deben = self.costaron.iter();
        let deben: Vec<String> = deben
            .map(|costo| costo.map_or("-".to_owned(), |costo| costo.to_string()))
            .collect();
        assert_eq!(costaron, deben, "{caso}: lo que costó cada venta");
    }
}

async fn una_bodega(prueba: &Prueba, azar: &mut Azar, n: u16, hubo: &mut Hubo) {
    let dueno = prueba.otra_bodega(n).await;
    let rosa = Quien {
        usuario: Uuid::from_u128(0xA2),
        ..dueno
    };
    let celular = format!("9002{n:05}");
    prueba
        .sembrar_persona(dueno.bodega, rosa.usuario, &celular, "vendedor")
        .await;
    prueba.con_nombre(rosa.usuario, ROSA).await;
    for producto in PRODUCTOS {
        creado(&prueba.base, dueno, producto).await;
    }
    let mut bodega = Bodega {
        prueba,
        dueno,
        rosa,
        libreta: Libreta::default(),
        ventas: Vec::new(),
        costaron: Vec::new(),
    };
    for paso in 0..PASOS {
        let id = 0x1000 + u128::from(paso);
        let que = azar.entre(0, 99);
        let llegadas = bodega.libreta.llegadas.len();
        match que {
            0..25 => bodega.llega(azar, id).await,
            25..42 => bodega.vende(azar, id).await,
            42..47 => bodega.anula_una_venta(azar).await,
            47..55 => bodega.cuenta(azar, id).await,
            55..59 => bodega.escribe(azar).await,
            // Lo demás necesita alguna.
            _ if llegadas == 0 => {}
            _ => {
                let n = azar.cual(llegadas);
                match que {
                    59..76 => bodega.completa(azar, n, hubo).await,
                    76..93 => bodega.anula(n, hubo).await,
                    _ => bodega.repite(azar, n, hubo).await,
                }
            }
        }
        if paso % 10 == 9 {
            bodega.como_esta(&format!("bodega {n}, paso {paso}")).await;
        }
    }
}

async fn cincuenta(prueba: Prueba, semilla: u64) {
    let mut azar = Azar(semilla);
    let mut hubo = Hubo::default();
    for n in 0..50 {
        una_bodega(&prueba, &mut azar, n, &mut hubo).await;
    }
    for que in TIENE_QUE_HABER {
        let cuantas = hubo.0.get(que).copied().unwrap_or_default();
        assert!(cuantas >= 10, "{que}: solo {cuantas}");
    }
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_20_cincuenta_bodegas_al_azar(_: PgPoolOptions, conexion: PgConnectOptions) {
    cincuenta(preparar(conexion), 23).await;
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_20_otras_cincuenta_al_azar(_: PgPoolOptions, conexion: PgConnectOptions) {
    cincuenta(preparar(conexion), 1_023).await;
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_20_cincuenta_mas_al_azar(_: PgPoolOptions, conexion: PgConnectOptions) {
    cincuenta(preparar(conexion), 2_023).await;
}

#[sqlx::test(migrator = "datos::MIGRADOR")]
async fn ca_20_las_ultimas_cincuenta_al_azar(_: PgPoolOptions, conexion: PgConnectOptions) {
    cincuenta(preparar(conexion), 3_023).await;
}
