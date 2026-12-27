//! El resumen en las pruebas (spec 015): poner cada cosa en su hora, el martes de la bodega, y la
//! segunda cuenta de «Siempre cuadra», que va venta por venta y pago por pago.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Debug;

use datos::{
    Base, DiaVendido, Ganancia, Ganancias, LineaVendida, MasVendido, Pago, Periodo, Quien, Resumen,
};
use dominio::Dinero;
use dominio::dia::Dia;
use dominio::horas::Momento;
use dominio::ventas::Medio;
use sqlx::{PgConnection, Row};
use uuid::Uuid;

use super::Prueba;
use super::clientes::{CARMEN, LUCIA, fiado};
use super::hechas::anulada;
use super::pagos::{DePago, pago, pago_anulado};
use super::productos::{LECHE, PAN, Pedido, creado};
use super::ventas::{
    ARROZ, Cuando, DIA, DeVenta, GASEOSA, Linea, PAPA, QUESO, YAPE, efectivo, monto, otro, peso,
    vendida,
};

pub const SALSA: Pedido = Pedido {
    id: 0x88,
    nombre: "Salsa de tomate",
    precio: 280,
    ..PAN
};

pub const HUEVO: Pedido = Pedido {
    id: 0x99,
    nombre: "Huevo inventado",
    precio: 60,
    ..PAN
};

pub const JABON: Pedido = Pedido {
    id: 0xAA,
    nombre: "Jabón inventado",
    precio: 300,
    ..PAN
};

// --- Días y horas, sin la base ni `dominio` ---

/// Cuántos días van desde el 1 de enero de 1970. El año se cuenta desde marzo: así el 29 de febrero
/// queda al final.
pub fn dia_numero(Dia { anio, mes, dia }: Dia) -> i64 {
    let [anio, mes, dia] = [anio, mes, dia].map(i64::from);
    let (anio, mes) = if mes < 3 {
        (anio - 1, mes + 9)
    } else {
        (anio, mes - 3)
    };
    let bisiestos = anio.div_euclid(4) - anio.div_euclid(100) + anio.div_euclid(400);
    365 * anio + bisiestos + (153 * mes + 2) / 5 + dia - 1 - 719_468
}

/// El día que lleva ese número. Se busca desde su primer día posible.
pub fn dia_de_numero(numero: i64) -> Dia {
    let inicio = |anio: i32, mes: i32| dia_numero(Dia { anio, mes, dia: 1 });
    let mut anio = i32::try_from(1970 + numero.div_euclid(366)).unwrap();
    while inicio(anio + 1, 1) <= numero {
        anio += 1;
    }
    let mes = (1..=12)
        .rev()
        .find(|&mes| inicio(anio, mes) <= numero)
        .unwrap();
    let dia = i32::try_from(numero - inicio(anio, mes) + 1).unwrap();
    Dia { anio, mes, dia }
}

pub fn escrito(numero: i64) -> String {
    let Dia { anio, mes, dia } = dia_de_numero(numero);
    format!("{anio:04}-{mes:02}-{dia:02}")
}

pub fn numero_de(dia: &str) -> i64 {
    dia_numero(super::hechas::dia(dia))
}

/// Milisegundos desde 1970 de una hora de Lima, como «2026-12-22 08:10:00».
pub fn lima(texto: &str) -> i64 {
    let (dia, hora) = texto.split_once(' ').unwrap();
    let partes: Vec<i64> = hora.split(':').map(|n| n.parse().unwrap()).collect();
    let [horas, minutos, segundos] = partes[..] else {
        panic!("no es una hora: {texto}");
    };
    // Lima va siempre 5 horas detrás de UTC.
    numero_de(dia) * DIA + ((horas + 5) * 3600 + minutos * 60 + segundos) * 1000
}

/// El día de Lima de esa hora.
fn dia_de_lima(hora: i64) -> i64 {
    (hora - 5 * 3_600_000).div_euclid(DIA)
}

// --- Lo que se responde ---

/// Lo de las dos funciones, en la misma `Lectura`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Vista {
    pub resumen: Resumen,
    pub ganancias: Ganancias,
}

pub async fn intentar_ver(base: &Base, bodega: Uuid, hoy: &str) -> Result<Vista, datos::Error> {
    let hoy = super::hechas::dia(hoy);
    let mut lectura = base.leer(bodega).await?;
    Ok(Vista {
        resumen: lectura.resumen(hoy).await?,
        ganancias: lectura.ganancias(hoy).await?,
    })
}

/// El resumen y las ganancias de esa bodega si hoy fuera `hoy`.
pub async fn ver_resumen(base: &Base, bodega: Uuid, hoy: &str) -> Vista {
    intentar_ver(base, bodega, hoy).await.unwrap()
}

impl Vista {
    /// Cada dato con su nombre, para decir cuál no cuadra. El dinero, en céntimos.
    fn datos(&self) -> Vec<(String, String)> {
        let Vista {
            resumen: r,
            ganancias: g,
        } = self;
        let mut van = vec![("hoy".to_owned(), r.hoy.clone())];
        for (nombre, p, g) in [
            ("de_hoy", &r.de_hoy, g.de_hoy),
            ("de_7_dias", &r.de_7_dias, g.de_7_dias),
            ("del_mes", &r.del_mes, g.del_mes),
        ] {
            let centimos = |dinero: Dinero| dinero.en_centimos().to_string();
            let productos = p.mas_vendidos.iter().map(|m| {
                let importe = m.importe.en_centimos();
                format!(
                    "{:x} {} {}u {}g {importe}",
                    m.producto.as_u128(),
                    m.nombre,
                    m.unidades,
                    m.gramos
                )
            });
            for (dato, vale) in [
                ("desde", p.desde.clone()),
                ("ventas", p.ventas.to_string()),
                ("vendido", centimos(p.vendido)),
                ("fiado", centimos(p.fiado)),
                ("efectivo", centimos(p.efectivo)),
                ("de_pagos", centimos(p.de_pagos)),
                ("devuelto", centimos(p.devuelto)),
                ("mas_vendidos", productos.collect::<Vec<_>>().join(", ")),
                ("ganancia", g.ganancia.map_or("-".to_owned(), centimos)),
                ("sin_costo", centimos(g.sin_costo)),
            ] {
                van.push((format!("{nombre}.{dato}"), vale));
            }
        }
        let dias = r.dias.iter();
        let dias: Vec<String> = dias
            .map(|d| format!("{} {}", d.dia, d.vendido.en_centimos()))
            .collect();
        van.push(("dias".to_owned(), dias.join(", ")));
        van
    }

    /// Lo que no cuadra con la segunda cuenta ni con las ventas que valen hoy, `(cuántas, vendido)`,
    /// según la lista del día.
    pub fn descuadres(&self, es: &Vista, de_la_lista: (i64, Dinero)) -> Vec<String> {
        let mut dicen: Vec<String> = self
            .datos()
            .into_iter()
            .zip(es.datos())
            .filter(|(responde, es)| responde != es)
            .map(|((dato, responde), (_, es))| format!("{dato} responde {responde} y es {es}"))
            .collect();
        let resumen = &self.resumen;
        let suman: i64 = resumen.dias.iter().map(|d| d.vendido.en_centimos()).sum();
        let en_7_dias = resumen.de_7_dias.vendido.en_centimos();
        if suman != en_7_dias {
            dicen.push(format!("dias suma {suman} y de_7_dias dice {en_7_dias}"));
        }
        let ultimo = resumen.dias.last().map(|d| d.vendido);
        let hoy = (resumen.de_hoy.ventas, resumen.de_hoy.vendido);
        if ultimo != Some(de_la_lista.1) || hoy != de_la_lista {
            dicen.push(format!(
                "hoy dice {hoy:?}, dias termina en {ultimo:?} y la lista de hoy dice {de_la_lista:?}"
            ));
        }
        dicen
    }
}

// --- La segunda cuenta ---

struct VentaLeida {
    dia: i64,
    medio: String,
    total: i64,
    redondeo: i64,
    /// El día en que se anuló.
    anulada: Option<i64>,
    lineas: Vec<LineaLeida>,
}

struct LineaLeida {
    /// El producto y su nombre de ahora.
    producto: Option<(Uuid, String)>,
    por_unidad: bool,
    cantidad: i64,
    importe: i64,
    costo: Option<i64>,
}

/// Un pago, o el redondeo de uno.
struct CobroLeido {
    dia: i64,
    en_efectivo: bool,
    es_pago: bool,
    monto: i64,
}

#[derive(Default)]
struct DeBodega {
    ventas: BTreeMap<Uuid, VentaLeida>,
    /// Solo los que valen, fila por fila.
    cobros: Vec<CobroLeido>,
}

/// Lo guardado en todas las bodegas, leído sin sumar nada.
pub struct Libros(BTreeMap<Uuid, DeBodega>);

impl Libros {
    pub async fn leer(directa: &mut PgConnection) -> Result<Self, sqlx::Error> {
        let mut bodegas: BTreeMap<Uuid, DeBodega> = BTreeMap::new();
        for fila in sqlx::query("SELECT id FROM bodegas")
            .fetch_all(&mut *directa)
            .await?
        {
            bodegas.insert(fila.get(0), DeBodega::default());
        }
        let anulaciones = "SELECT bodega_id, venta_id, floor(extract(epoch FROM en) * 1000)::bigint
                             FROM anulaciones";
        let anulaciones: BTreeMap<(Uuid, Uuid), i64> = sqlx::query(anulaciones)
            .fetch_all(&mut *directa)
            .await?
            .iter()
            .map(|f| ((f.get(0), f.get(1)), dia_de_lima(f.get(2))))
            .collect();
        let ventas = "SELECT bodega_id, id, floor(extract(epoch FROM hora) * 1000)::bigint, medio,
                             total, redondeo FROM ventas";
        for f in sqlx::query(ventas).fetch_all(&mut *directa).await? {
            let (bodega, id): (Uuid, Uuid) = (f.get(0), f.get(1));
            let venta = VentaLeida {
                dia: dia_de_lima(f.get(2)),
                medio: f.get(3),
                total: f.get(4),
                redondeo: f.get(5),
                anulada: anulaciones.get(&(bodega, id)).copied(),
                lineas: Vec::new(),
            };
            let de = bodegas.entry(bodega).or_default();
            de.ventas.insert(id, venta);
        }
        let nombres: BTreeMap<(Uuid, Uuid), String> =
            sqlx::query("SELECT bodega_id, id, nombre FROM productos")
                .fetch_all(&mut *directa)
                .await?
                .iter()
                .map(|f| ((f.get(0), f.get(1)), f.get(2)))
                .collect();
        let lineas =
            "SELECT bodega_id, venta_id, producto_id, modo, coalesce(cantidad, 0), importe,
                             costo FROM venta_lineas";
        for f in sqlx::query(lineas).fetch_all(&mut *directa).await? {
            let bodega: Uuid = f.get(0);
            let producto: Option<Uuid> = f.get(2);
            let linea = LineaLeida {
                producto: producto.map(|id| {
                    let nombre = nombres.get(&(bodega, id)).cloned();
                    (id, nombre.unwrap_or_default())
                }),
                por_unidad: f.get::<&str, _>(3) == "unidad",
                cantidad: f.get(4),
                importe: f.get(5),
                costo: f.get(6),
            };
            let de = bodegas.entry(bodega).or_default();
            if let Some(venta) = de.ventas.get_mut(&f.get(1)) {
                venta.lineas.push(linea);
            }
        }
        let cuentas = "SELECT bodega_id, id, tipo, coalesce(medio, ''), cambio, anula,
                              floor(extract(epoch FROM hora) * 1000)::bigint
                         FROM movimientos_cuenta";
        let cuentas = sqlx::query(cuentas).fetch_all(&mut *directa).await?;
        let devueltos: BTreeSet<(Uuid, Uuid)> = cuentas
            .iter()
            .filter_map(|f| Some((f.get(0), f.get::<Option<Uuid>, _>(5)?)))
            .collect();
        for f in &cuentas {
            let (bodega, id, tipo): (Uuid, Uuid, &str) = (f.get(0), f.get(1), f.get(2));
            let es_pago = tipo == "pago";
            if (!es_pago && tipo != "redondeo") || devueltos.contains(&(bodega, id)) {
                continue;
            }
            let de = bodegas.entry(bodega).or_default();
            de.cobros.push(CobroLeido {
                dia: dia_de_lima(f.get(6)),
                en_efectivo: f.get::<&str, _>(3) == "efectivo",
                es_pago,
                monto: -f.get::<i64, _>(4),
            });
        }
        Ok(Self(bodegas))
    }

    pub fn bodegas(&self) -> Vec<Uuid> {
        self.0.keys().copied().collect()
    }

    /// El último día en que esa bodega vendió, cobró o anuló.
    pub fn ultimo_dia(&self, bodega: Uuid) -> Option<i64> {
        let DeBodega { ventas, cobros } = &self.0[&bodega];
        let de_ventas = ventas.values().flat_map(|v| [Some(v.dia), v.anulada]);
        let de_cobros = cobros.iter().map(|c| Some(c.dia));
        de_ventas.chain(de_cobros).flatten().max()
    }

    /// Lo que tiene que decir el resumen de esa bodega si hoy fuera `hoy`, según `valores.md`.
    pub fn contar(&self, bodega: Uuid, hoy: i64) -> Vista {
        let de = &self.0[&bodega];
        let del_mes = hoy - i64::from(dia_de_numero(hoy).dia) + 1;
        let (de_hoy, gano_hoy) = de.periodo(hoy, hoy);
        let (de_7_dias, gano_en_7) = de.periodo(hoy - 6, hoy);
        let (del_mes, gano_en_el_mes) = de.periodo(del_mes, hoy);
        let dias = (hoy - 6..=hoy).map(|dia| DiaVendido {
            dia: escrito(dia),
            vendido: de.periodo(dia, dia).0.vendido,
        });
        Vista {
            resumen: Resumen {
                hoy: escrito(hoy),
                de_hoy,
                de_7_dias,
                del_mes,
                dias: dias.collect(),
            },
            ganancias: Ganancias {
                de_hoy: gano_hoy,
                de_7_dias: gano_en_7,
                del_mes: gano_en_el_mes,
            },
        }
    }
}

impl DeBodega {
    fn periodo(&self, desde: i64, hoy: i64) -> (Periodo, Ganancia) {
        let (mut ventas, mut vendido, mut fiado, mut de_ventas) = (0, 0, 0, 0);
        let (mut ganado, mut sin_costo, mut devuelto) = (0, 0, 0);
        let mut se_sabe = false;
        // Por producto: nombre, unidades, gramos e importe.
        let mut productos: BTreeMap<Uuid, (String, i64, i64, i64)> = BTreeMap::new();
        for venta in self.ventas.values() {
            if let Some(cuando) = venta.anulada {
                // Se cobró en billetes antes del periodo y se deshizo en él.
                if venta.medio == "efectivo"
                    && venta.dia < desde
                    && cuando >= desde
                    && cuando <= hoy
                {
                    devuelto += venta.total;
                }
                continue;
            }
            if venta.dia < desde || venta.dia > hoy {
                continue;
            }
            ventas += 1;
            vendido += venta.total;
            match venta.medio.as_str() {
                "fiado" => fiado += venta.total,
                "efectivo" => de_ventas += venta.total,
                _ => {}
            }
            let mut con_costo = false;
            for linea in &venta.lineas {
                match linea.costo {
                    Some(costo) => {
                        ganado += linea.importe - costo;
                        con_costo = true;
                    }
                    None => sin_costo += linea.importe,
                }
                if let Some((id, nombre)) = &linea.producto {
                    let van = productos
                        .entry(*id)
                        .or_insert_with(|| (nombre.clone(), 0, 0, 0));
                    if linea.por_unidad {
                        van.1 += linea.cantidad;
                    } else {
                        van.2 += linea.cantidad;
                    }
                    van.3 += linea.importe;
                }
            }
            if con_costo {
                ganado -= venta.redondeo;
                se_sabe = true;
            }
        }
        let mut de_pagos = 0;
        for cobro in &self.cobros {
            if cobro.dia < desde || cobro.dia > hoy {
                continue;
            }
            if !cobro.es_pago {
                ganado -= cobro.monto;
            } else if cobro.en_efectivo {
                de_pagos += cobro.monto;
            }
        }
        let mut mas_vendidos: Vec<MasVendido> = productos
            .into_iter()
            .map(
                |(producto, (nombre, unidades, gramos, importe))| MasVendido {
                    producto,
                    nombre,
                    unidades,
                    gramos,
                    importe: Dinero::centimos(importe),
                },
            )
            .collect();
        // Rust compara los textos byte por byte.
        mas_vendidos.sort_by(|a, b| {
            (b.importe, &a.nombre, a.producto).cmp(&(a.importe, &b.nombre, b.producto))
        });
        mas_vendidos.truncate(3);
        let periodo = Periodo {
            desde: escrito(desde),
            ventas,
            vendido: Dinero::centimos(vendido),
            fiado: Dinero::centimos(fiado),
            efectivo: Dinero::centimos(de_ventas + de_pagos),
            de_pagos: Dinero::centimos(de_pagos),
            devuelto: Dinero::centimos(devuelto),
            mas_vendidos,
        };
        let ganancia = Ganancia {
            ganancia: (se_sabe || ventas == 0).then_some(Dinero::centimos(ganado)),
            sin_costo: Dinero::centimos(sin_costo),
        };
        (periodo, ganancia)
    }
}

// --- Poner cada cosa en su hora ---

/// `cantidad` unidades a `precio`.
pub fn unidades(producto: Pedido, cantidad: i64, precio: i64) -> LineaVendida {
    (producto.id, cantidad, precio).vendida()
}

/// Una venta con todas sus horas escritas a mano.
#[derive(Clone, Debug)]
pub struct EnSuHora<'a> {
    pub id: u128,
    /// Cuándo se hizo, en Lima.
    pub hecha: &'a str,
    /// Cuándo llegó al servidor.
    pub llego: &'a str,
    /// Cuándo se había cerrado la sesión, si se hizo después de eso.
    pub cierre: Option<&'a str>,
    /// Lo que dijo el celular, si no es lo que corresponde.
    pub total: Option<i64>,
    pub lineas: &'a [LineaVendida],
    pub pago: Pago,
}

impl EnSuHora<'_> {
    /// Como llega a `Escritura::vender`.
    pub fn pedida(&self) -> DeVenta<LineaVendida> {
        let hora = lima(self.hecha);
        DeVenta {
            id: self.id,
            lineas: self.lineas.to_vec(),
            pago: self.pago,
            total: self.total,
            hora,
            reloj: lima(self.llego),
            llega: lima(self.llego),
            cuando: Cuando::Este(Momento {
                hora,
                corregida: false,
                cierre: self.cierre.map(lima),
            }),
        }
    }
}

impl Prueba {
    /// Otra bodega inventada, con su dueño. Todas usan los mismos identificadores adentro.
    pub async fn otra_bodega(&self, n: u16) -> Quien {
        let quien = Quien {
            bodega: Uuid::from_u128(0xB0_0000 + u128::from(n)),
            usuario: Uuid::from_u128(0xA1),
            dispositivo: super::DISPOSITIVO,
        };
        self.sql(&format!(
            "INSERT INTO bodegas (id, nombre) VALUES ('{}', 'Bodega inventada {n}')",
            quien.bodega
        ))
        .await;
        self.sembrar_persona(quien.bodega, quien.usuario, &format!("9001{n:05}"), "dueno")
            .await;
        quien
    }

    /// Crea `pedido` y anota lo último que se pagó por él, `(pagado, cantidad)`.
    pub async fn con_costo(&self, quien: Quien, pedido: Pedido, compra: Option<(i64, i64)>) {
        creado(&self.base, quien, pedido).await;
        if let Some(compra) = compra {
            self.sembrar_costo(quien, pedido.id, compra, pedido.por_kilo, 1)
                .await;
        }
    }

    /// La guarda `Escritura::vender`, que le pone su costo a cada línea.
    pub async fn vendida_en_su_hora(&self, quien: Quien, venta: &EnSuHora<'_>) {
        vendida(&self.base, quien, &venta.pedida()).await;
        self.sql(&format!(
            "UPDATE ventas SET recibida_en = timestamp '{}' AT TIME ZONE 'America/Lima'
              WHERE bodega_id = '{}' AND id = '{}'",
            venta.llego,
            quien.bodega,
            Uuid::from_u128(venta.id)
        ))
        .await;
    }

    /// Una venta que llega en el momento, a una hora de Lima.
    pub async fn vendida_el(
        &self,
        quien: Quien,
        id: u128,
        en_lima: &str,
        lineas: &[LineaVendida],
        pago: Pago,
    ) {
        let venta = EnSuHora {
            id,
            hecha: en_lima,
            llego: en_lima,
            cierre: None,
            total: None,
            lineas,
            pago,
        };
        self.vendida_en_su_hora(quien, &venta).await;
    }

    pub async fn anulada_el(&self, quien: Quien, venta: u128, en_lima: &str) {
        anulada(&self.base, quien, venta).await;
        self.sql(&format!(
            "UPDATE anulaciones SET en = timestamp '{en_lima}' AT TIME ZONE 'America/Lima'
              WHERE bodega_id = '{}' AND venta_id = '{}'",
            quien.bodega,
            Uuid::from_u128(venta)
        ))
        .await;
    }

    /// Un pago con su redondeo escrito a mano.
    pub async fn pagado_el(&self, quien: Quien, pago: DePago, redondeo: i64, en_lima: &str) {
        self.sembrar_pago(quien, pago, redondeo, lima(en_lima))
            .await;
    }

    pub async fn pago_anulado_el(&self, quien: Quien, pago: u128, en_lima: &str) {
        pago_anulado(&self.base, quien, pago).await;
        self.sql(&format!(
            "UPDATE movimientos_cuenta SET en = timestamp '{en_lima}' AT TIME ZONE 'America/Lima'
              WHERE bodega_id = '{0}'
                AND anula IN (SELECT id FROM movimientos_cuenta
                               WHERE bodega_id = '{0}' AND '{1}' IN (id, de_pago))",
            quien.bodega,
            Uuid::from_u128(pago)
        ))
        .await;
    }

    /// Lo que cuenta la segunda cuenta de esa bodega si hoy fuera `hoy`.
    pub async fn segunda_cuenta(&self, bodega: Uuid, hoy: &str) -> Vista {
        let mut directa = self.admin.acquire().await.unwrap();
        let libros = Libros::leer(&mut directa).await.unwrap();
        libros.contar(bodega, numero_de(hoy))
    }

    /// «El martes de la bodega» (`valores.md`), entero. Se mira con hoy en el 22 de diciembre de 2026.
    pub async fn sembrar_el_martes(&self, quien: Quien) {
        for (pedido, compra) in [
            (LECHE, Some((380, 1))),
            (SALSA, Some((4560, 24))),
            (GASEOSA, Some((2400, 12))),
            (ARROZ, Some((450, 1))),
            (HUEVO, Some((960, 30))),
            (JABON, Some((1000, 12))),
            (PAPA, Some((250, 1000))),
            (QUESO, Some((4500, 3000))),
            (PAN, None),
        ] {
            self.con_costo(quien, pedido, compra).await;
        }
        self.sembrar_cliente(quien, CARMEN).await;
        self.sembrar_cliente(quien, LUCIA).await;
        let billete = efectivo(50_000);
        let leches = |cantidad| unidades(LECHE, cantidad, 450);
        let papa = peso(PAPA.id, 677, 350, 237);

        // Antes del 22.
        self.vendida_el(quien, 0x301, "2026-12-03 09:00:00", &[leches(30)], YAPE)
            .await;
        let queso = monto(QUESO.id, 39_830, 2200, 18_105);
        self.vendida_el(quien, 0x302, "2026-12-03 17:00:00", &[queso], billete)
            .await;
        for (dia, importe, gramos, pago) in [
            (16, 4320, 1964, billete),
            (17, 3240, 1473, billete),
            (18, 6180, 2809, billete),
            (19, 6950, 3159, billete),
            (20, 3600, 1636, billete),
            (21, 4973, 2260, Pago::Tarjeta),
        ] {
            let [temprano, tarde] =
                ["09:00:00", "17:00:00"].map(|hora| format!("2026-12-{dia} {hora}"));
            let id = 0x100 * dia;
            self.vendida_el(quien, id + 1, &temprano, &[leches(4)], YAPE)
                .await;
            let queso = monto(QUESO.id, importe, 2200, gramos);
            self.vendida_el(quien, id + 2, &tarde, &[queso], pago).await;
        }
        let para_lucia = peso(PAPA.id, 2449, 350, 857);
        self.vendida_el(
            quien,
            0x2103,
            "2026-12-21 18:00:00",
            &[para_lucia],
            fiado(LUCIA),
        )
        .await;
        self.vendida_el(quien, 0x2104, "2026-12-21 19:00:00", &[papa], billete)
            .await;

        // El martes.
        for (id, hora, lineas, pago) in [
            (
                0x2201,
                "2026-12-22 08:10:00",
                vec![leches(2), unidades(PAN, 5, 30)],
                billete,
            ),
            (0x2206, "2026-12-22 08:40:00", vec![leches(2)], billete),
            (
                0x2202,
                "2026-12-22 09:30:00",
                vec![unidades(SALSA, 3, 280), unidades(ARROZ, 1, 560)],
                YAPE,
            ),
            (
                0x2203,
                "2026-12-22 10:42:00",
                vec![leches(2), unidades(GASEOSA, 2, 300)],
                fiado(CARMEN),
            ),
            (
                0x2204,
                "2026-12-22 11:05:00",
                vec![papa, otro(340)],
                billete,
            ),
            (
                0x2205,
                "2026-12-22 12:00:00",
                vec![leches(1), unidades(HUEVO, 8, 60), unidades(JABON, 1, 300)],
                Pago::Tarjeta,
            ),
        ] {
            self.vendida_el(quien, id, hora, &lineas, pago).await;
        }
        let paga = pago(0x71, LUCIA, 850, Medio::Efectivo);
        self.pagado_el(quien, paga, 7, "2026-12-22 12:30:00").await;
        self.anulada_el(quien, 0x2206, "2026-12-22 08:50:00").await;
        self.anulada_el(quien, 0x2104, "2026-12-22 09:00:00").await;
    }
}
