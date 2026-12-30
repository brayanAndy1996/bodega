//! Los vendedores (spec 023): agregarlos, darles un código y quitarlos, y lo que quedó de cada uno.

use datos::{
    Base, ConCodigo, ConSuPin, EstadoDeVendedor, Huella, NuevoVendedor, PideElDueno, Quien,
    SinAcceso, Vendedor, Vendido,
};
use dominio::clientes::NombreCliente;
use dominio::horas::{Relojes, situar};
use uuid::Uuid;

use super::ventas::{Cuando, DeVenta, YAPE, entregar_en, otro, venta};
use super::{DISPOSITIVO, HUELLA_A, PIN_HASH, Prueba, QUIEN_A, celular};

/// María, en A. Su número y su nombre son inventados.
pub const MARIA: Uuid = Uuid::from_u128(0xA2);
pub const DE_MARIA: &str = "900000002";

/// María en el celular con que se siembra la sesión del dueño.
pub const COMO_MARIA: Quien = Quien {
    usuario: MARIA,
    ..QUIEN_A
};

/// Lo que pide el dueño de A, con la sesión que siembra [`Prueba::sembrar`].
pub const PIDE_A: PideElDueno<'static> = PideElDueno {
    quien: Quien {
        dispositivo: DISPOSITIVO,
        ..QUIEN_A
    },
    sesion: &HUELLA_A,
};

pub fn nombre(texto: &str) -> NombreCliente {
    NombreCliente::leer(texto).unwrap()
}

/// Con el PIN que se siembra, que es el del dueño mientras la prueba no lo cambie. Igual que [`agregar`] y
/// [`dar_codigo`].
pub async fn intentar_agregar(
    base: &Base,
    pide: PideElDueno<'_>,
    id: Uuid,
    como: &str,
    numero: &str,
    codigo: &Huella,
) -> Result<ConCodigo, datos::Error> {
    agregar_con(base, pide.con_su_pin(PIN_HASH), id, como, numero, codigo).await
}

/// Con el PIN cifrado que se diga.
pub async fn agregar_con(
    base: &Base,
    pide: ConSuPin<'_>,
    id: Uuid,
    como: &str,
    numero: &str,
    codigo: &Huella,
) -> Result<ConCodigo, datos::Error> {
    let nuevo = NuevoVendedor {
        id,
        nombre: &nombre(como),
        celular: &celular(numero),
    };
    base.agregar_vendedor(pide, nuevo, codigo).await
}

pub async fn agregar(
    base: &Base,
    pide: PideElDueno<'_>,
    id: Uuid,
    como: &str,
    numero: &str,
    codigo: &Huella,
) -> ConCodigo {
    intentar_agregar(base, pide, id, como, numero, codigo)
        .await
        .unwrap()
}

pub async fn dar_codigo(
    base: &Base,
    pide: PideElDueno<'_>,
    vendedor: Uuid,
    codigo: &Huella,
) -> ConCodigo {
    let pide = pide.con_su_pin(PIN_HASH);
    base.dar_codigo(pide, vendedor, codigo).await.unwrap()
}

pub async fn quitar(base: &Base, pide: PideElDueno<'_>, vendedor: Uuid) -> SinAcceso {
    base.quitar_vendedor(pide, vendedor).await.unwrap()
}

/// Qué respondió, sin los datos de la persona.
pub fn con_codigo(sale: &ConCodigo) -> &'static str {
    match sale {
        ConCodigo::Listo { .. } => "listo",
        ConCodigo::SesionCerrada => "sesión cerrada",
        ConCodigo::NoExiste => "no existe",
        ConCodigo::YaGuardado => "ya guardado",
        ConCodigo::SinVendedores => "sin vendedores",
        ConCodigo::Lleno => "lleno",
        ConCodigo::NumeroAjeno => "número ajeno",
        ConCodigo::SoloVer => "solo ver",
    }
}

pub fn sin_acceso(sale: &SinAcceso) -> &'static str {
    match sale {
        SinAcceso::Listo(_) => "listo",
        SinAcceso::SesionCerrada => "sesión cerrada",
        SinAcceso::NoExiste => "no existe",
    }
}

/// Como quedó, y cuándo vence su código. Falla si no se creó.
pub fn listo(sale: ConCodigo) -> (Vendedor, i64) {
    match sale {
        ConCodigo::Listo { vendedor, vence } => (vendedor, vence),
        otro => panic!("no se creó el código: {}", con_codigo(&otro)),
    }
}

/// Como quedó. Falla si no se le quitó.
pub fn quitado(sale: SinAcceso) -> Vendedor {
    match sale {
        SinAcceso::Listo(vendedor) => vendedor,
        otro => panic!("no se le quitó: {}", sin_acceso(&otro)),
    }
}

/// `final del id|nombre|celular|estado|si tiene código|si se usó`.
pub fn visto(vendedor: &Vendedor) -> String {
    let estado = match vendedor.estado {
        EstadoDeVendedor::PorEntrar => "por entrar",
        EstadoDeVendedor::ConAcceso => "con acceso",
        EstadoDeVendedor::SinAcceso => "sin acceso",
        EstadoDeVendedor::SinAccesoPorPlan => "sin acceso por el plan",
    };
    let si = |hay: bool| if hay { "sí" } else { "no" };
    format!(
        "{}|{}|{}|{estado}|{}|{}",
        &vendedor.id.to_string()[34..],
        vendedor.nombre,
        vendedor.celular,
        si(vendedor.codigo_vence.is_some()),
        si(vendedor.usado.is_some())
    )
}

impl Prueba {
    /// A, B, los administradores, y María en A con su PIN y su nombre.
    pub async fn sembrar_con_maria(&self) {
        self.sembrar_con_vendedor().await;
        self.con_nombre(MARIA, "María").await;
    }

    /// A una persona sembrada, que tiene PIN, le pone nombre: así quedan las que agrega el dueño.
    pub async fn con_nombre(&self, persona: Uuid, nombre: &str) {
        self.sql(&format!(
            "UPDATE usuarios SET nombre = '{nombre}' WHERE id = '{persona}'"
        ))
        .await;
    }

    /// Alguien con acceso que todavía no creó su PIN, puesto a mano: así lo que no prueba agregarlo no
    /// depende de `agregar_vendedor`. Sin código.
    pub async fn sembrar_sin_pin(&self, bodega: Uuid, id: Uuid, nombre: &str, celular: &str) {
        self.sql(&format!(
            "INSERT INTO usuarios (bodega_id, id, celular, rol, nombre)
             VALUES ('{bodega}', '{id}', '{celular}', 'vendedor', '{nombre}')"
        ))
        .await;
    }

    /// Un número ocupado por error: en esa bodega, alguien con acceso, sin PIN y con el código vencido.
    pub async fn ocupar(&self, bodega: Uuid, id: Uuid, celular: &str) {
        self.sembrar_sin_pin(bodega, id, "Rosa", celular).await;
        let quien = Quien {
            bodega,
            usuario: id,
            ..QUIEN_A
        };
        self.sembrar_codigo(quien, &[0xEE; 32], "24 hours").await;
    }

    /// Le quita el acceso a mano, por el plan o no: solo lo de la persona.
    pub async fn sin_acceso_a_mano(&self, persona: Uuid, por_plan: bool) {
        self.sql(&format!(
            "UPDATE usuarios SET activo = false, por_plan = {por_plan} WHERE id = '{persona}'"
        ))
        .await;
    }

    /// Los vendedores de una bodega como están guardados: `final del id|nombre|celular|acceso|por el
    /// plan|si tiene PIN`.
    pub async fn vendedores_guardados(&self, bodega: Uuid) -> Vec<String> {
        self.textos(&format!(
            "SELECT concat_ws('|', right(id::text, 2), nombre, celular, activo, por_plan,
                              pin_hash IS NOT NULL)
               FROM usuarios WHERE bodega_id = '{bodega}' AND rol = 'vendedor' ORDER BY 1"
        ))
        .await
    }

    /// Las sesiones de A: `huella|motivo|si se le quitó el acceso|si es conocida`.
    pub async fn como_quedaron(&self) -> Vec<String> {
        self.textos(&format!(
            "SELECT concat_ws('|', encode(substr(huella, 1, 1), 'hex'), coalesce(motivo_cierre, '-'),
                              apartada_en IS NOT NULL, conocido)
               FROM sesiones WHERE bodega_id = '{}' ORDER BY 1",
            super::A
        ))
        .await
    }

    /// La hora de una columna de la sesión con la huella `[n; 32]`, en milisegundos; -1 si está vacía.
    pub async fn hora_de(&self, n: u8, columna: &str) -> i64 {
        self.texto(&format!(
            "SELECT coalesce(floor(extract(epoch FROM {columna}) * 1000)::bigint, -1)::text
               FROM sesiones WHERE huella = decode(repeat('{n:02x}', 32), 'hex')"
        ))
        .await
        .parse()
        .unwrap()
    }
}

/// Lo que llega con el token `[n; 32]` de una venta hecha a esa hora, en milisegundos: como el servidor,
/// que mira de quién es la sesión que la envía, quién vendió y cuándo.
pub async fn enviar(base: &Base, n: u8, id: u128, hora: i64) -> Vendido {
    let pedida = DeVenta {
        hora,
        ..venta(id, &[otro(150)], YAPE)
    };
    let entrega = base.entrega(&[n; 32]).await.unwrap();
    let entrega = entrega.expect("ese token ya no entrega nada");
    let relojes = Relojes {
        al_vender: pedida.hora,
        al_enviar: pedida.reloj,
        ahora: pedida.llega,
    };
    let vendio = base.quien_vendio(&entrega, relojes.calculada());
    let (quien, sesion) = vendio.await.unwrap();
    let cuando = situar(relojes, sesion, entrega.apartado);
    let pedida = DeVenta {
        cuando: cuando.map_or(Cuando::FueraDePlazo, Cuando::Este),
        ..pedida
    };
    let mut escritura = base.escribir(quien.bodega).await.unwrap();
    let entrego = entrega.quien.usuario;
    let vendido = entregar_en(&mut escritura, quien, entrego, &pedida).await;
    let vendido = vendido.unwrap();
    if matches!(vendido, Vendido::Nueva(_)) {
        escritura.confirmar_aunque_solo_ver().await.unwrap();
    }
    vendido
}

/// De una venta: `final del id|quién vendió|quién la envió, si fue otro|marcas`.
pub const DE_QUIEN: &str = "concat_ws('|', right(v.id::text, 2), right(v.usuario_id::text, 2),
                                      coalesce(right(v.entrego_id::text, 2), '-'), v.marcas)";
