//! El código con que se crea un PIN, y liberar un número (spec 021).

use datos::{Base, CodigoCreado, Entrada, Huella, Liberada, Quien, Restablecer, Restablecido};
use uuid::Uuid;

use super::panel::{EJEMPLO, desde};
use super::{A, PIN_HASH, Prueba, QUIEN_A};

/// La huella de un código, como la guarda la base.
pub const CODIGO: Huella = [0xC0; 32];
pub const OTRO_CODIGO: Huella = [0xC1; 32];

pub const VENDEDOR: Quien = Quien {
    usuario: Uuid::from_u128(0xA2),
    ..QUIEN_A
};

/// Esa persona en el celular `n`.
pub fn en(quien: Quien, n: u8) -> Quien {
    Quien {
        dispositivo: Uuid::from_u128(0xD0 + u128::from(n)),
        ..quien
    }
}

/// Entrar cerrando los demás, con el PIN del principio y la huella `[n; 32]`.
pub fn cerrando(quien: Quien, huella: &Huella) -> Entrada<'_> {
    Entrada {
        quien,
        pin_hash: PIN_HASH,
        huella,
        modelo: None,
        cerrar: None,
        cerrar_los_demas: true,
    }
}

pub async fn crear_codigo(base: &Base, bodega: Uuid, huella: Huella) -> CodigoCreado {
    let creado = base.guardar_codigo_de_pin(desde(EJEMPLO), bodega, |_| huella);
    creado.await.unwrap()
}

/// Sin modelo ni topes que dejar en cero.
pub fn restablecer<'a>(
    quien: Quien,
    codigo: &'a Huella,
    pin_hash: &'a str,
    sesion: &'a Huella,
) -> Restablecer<'a> {
    Restablecer {
        quien,
        codigo,
        pin_hash,
        sesion,
        modelo: None,
        topes: &[],
    }
}

/// Cuándo se creó el código que se usó, o nada si no servía. Que no haya lugar es de la 023, y solo le pasa a
/// un vendedor: quien no lo espera, falla.
pub fn cuando_se_creo(usado: Restablecido) -> Option<i64> {
    match usado {
        Restablecido::Listo { creado } => Some(creado),
        Restablecido::NoSirve => None,
        Restablecido::Llena => panic!("no había lugar para ese celular"),
    }
}

pub fn que_paso_al_liberar(liberada: &Liberada) -> &'static str {
    match liberada {
        Liberada::Lista(_) => "lista",
        Liberada::Activada => "activada",
        Liberada::NoExiste => "no existe",
    }
}

pub async fn liberar(base: &Base, bodega: Uuid) -> &'static str {
    que_paso_al_liberar(&base.liberar_numero(desde(EJEMPLO), bodega).await.unwrap())
}

impl Prueba {
    /// Un vendedor en A, y los administradores.
    pub async fn sembrar_con_vendedor(&self) {
        self.sembrar().await;
        self.sembrar_administradores().await;
        self.sembrar_persona(A, VENDEDOR.usuario, "900000002", "vendedor")
            .await;
    }

    /// Un código puesto con `mb_migra`, creado hace ese tiempo: así lo que no prueba crearlo no depende
    /// de `guardar_codigo_de_pin`. Reemplaza al que hubiera. Da cuándo se creó, en milisegundos.
    pub async fn sembrar_codigo(&self, quien: Quien, huella: &Huella, hace: &str) -> i64 {
        self.texto(&format!(
            "INSERT INTO codigos_de_pin (bodega_id, usuario_id, huella, creado_en)
             VALUES ('{}', '{}', decode(repeat('{:02x}', 32), 'hex'), now() - interval '{hace}')
             ON CONFLICT (bodega_id, usuario_id) DO UPDATE
                SET huella = excluded.huella, creado_en = excluded.creado_en
             RETURNING floor(extract(epoch FROM creado_en) * 1000)::bigint::text",
            quien.bodega, quien.usuario, huella[0]
        ))
        .await
        .parse()
        .unwrap()
    }

    /// Los códigos guardados: `bodega|persona|primer byte de su huella`.
    pub async fn codigos_guardados(&self) -> Vec<String> {
        self.textos(
            "SELECT concat_ws('|', right(bodega_id::text, 1), right(usuario_id::text, 2),
                              encode(substr(huella, 1, 1), 'hex'))
               FROM codigos_de_pin ORDER BY 1",
        )
        .await
    }

    /// Todo lo guardado, también lo del panel y los códigos.
    pub async fn foto_entera(&self) -> Vec<String> {
        let mut todo = self.foto_del_panel().await;
        let codigos = "SELECT 'codigo' || t::text FROM codigos_de_pin t ORDER BY 1";
        todo.extend(self.textos(codigos).await);
        todo
    }

    /// La bitácora de una bodega en el orden en que se escribió:
    /// `persona|celular|acción|primer byte de la sesión que dice el objeto`.
    pub async fn anotado_en(&self, bodega: Uuid) -> Vec<String> {
        self.textos(&format!(
            "SELECT concat_ws('|', right(b.usuario_id::text, 2), right(b.dispositivo::text, 2),
                              b.accion,
                              coalesce(encode(substr(s.huella, 1, 1), 'hex'), b.objeto::text, '-'))
               FROM bitacora b
               LEFT JOIN sesiones s ON s.bodega_id = b.bodega_id AND s.id = b.objeto
              WHERE b.bodega_id = '{bodega}' ORDER BY b.en, b.cmin::text::int, 1"
        ))
        .await
    }

    /// El PIN cifrado de esa persona.
    pub async fn hash_de(&self, quien: Quien) -> String {
        self.texto(&format!(
            "SELECT pin_hash FROM usuarios WHERE id = '{}'",
            quien.usuario
        ))
        .await
    }

    /// Los celulares con alguna sesión sin cerrar en A: los dos últimos signos de cada uno.
    pub async fn celulares_sin_cerrar(&self) -> Vec<String> {
        self.textos(&format!(
            "SELECT DISTINCT right(dispositivo::text, 2) FROM sesiones
              WHERE bodega_id = '{A}' AND cerrada_en IS NULL ORDER BY 1"
        ))
        .await
    }

    /// Desde ahora no se puede anotar en esa bitácora.
    pub async fn llenar(&self, bitacora: &str) {
        self.sql(&format!(
            "ALTER TABLE {bitacora} ADD CONSTRAINT llena CHECK (false) NOT VALID"
        ))
        .await;
    }
}
