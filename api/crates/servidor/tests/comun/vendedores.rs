//! Montaje de las pruebas de «Vendedores» (spec 023): sus errores, los pedidos de sus rutas y cómo queda una
//! persona en la base.
//!
//! La bodega 1 es la de los ejemplos, y María, su vendedora. Su celular es también el del dueño de la bodega 2:
//! las vecinas de estas pruebas empiezan en la 3.

use axum::Router;
use serde_json::{Value, json};
use tokio::task::JoinHandle;

use super::fotos::mandar;
use super::panel::bodega_id;
use super::pin::{RelojDetenido, UN_DIA_EN_MS};
use super::{Fallo, HASH_DE_PIN, PIN, Prueba, Respuesta, aparato, pedir, reloj};

pub const MARIA: &str = "900000002";
/// El celular de otro vendedor, y el de alguien que no está en ninguna bodega.
pub const ROSA: &str = "900000011";
pub const NADIE: &str = "900000099";
pub const VENDEDORES: &str = "/v1/dueno/vendedores";

// --- Errores, copiados de `contrato/valores.md` ---

pub const NOMBRE_DE_VENDEDOR_INVALIDO: Fallo = (
    422,
    r#"{"codigo":"nombre_de_vendedor_invalido","mensaje":"Escribe el nombre del vendedor con letras o números, 40 como máximo."}"#,
);
pub const VENDEDOR_NO_EXISTE: Fallo = (
    404,
    r#"{"codigo":"vendedor_no_existe","mensaje":"Ese vendedor no está en tu bodega."}"#,
);
pub const VENDEDOR_YA_GUARDADO: Fallo = (
    409,
    r#"{"codigo":"vendedor_ya_guardado","mensaje":"Ese vendedor ya se había guardado. Míralo en tu lista."}"#,
);
pub const PLAN_SIN_VENDEDORES: Fallo = (
    409,
    r#"{"codigo":"plan_sin_vendedores","mensaje":"Tu plan Básico no incluye vendedores."}"#,
);
pub const TOPE_DE_VENDEDORES: Fallo = (
    409,
    r#"{"codigo":"tope_de_vendedores","mensaje":"Ya tienes 10 vendedores con acceso. Quítaselo a uno que ya no trabaje."}"#,
);
pub const NUMERO_DE_OTRA_CUENTA: Fallo = (
    409,
    r#"{"codigo":"numero_de_otra_cuenta","mensaje":"Ese número ya tiene cuenta en Mi Bodega. Usa otro, o que su otra bodega le quite primero el acceso."}"#,
);

/// Los cuatro motivos que se le dicen a un vendedor.
pub const RETIRADO: Fallo = (
    401,
    r#"{"codigo":"sesion_cerrada","mensaje":"El dueño de la bodega te quitó el acceso."}"#,
);
pub const SIN_VENDEDORES_POR_EL_PLAN: Fallo = (
    401,
    r#"{"codigo":"sesion_cerrada","mensaje":"La bodega cambió de plan y sus vendedores ya no pueden entrar. Habla con el dueño."}"#,
);
pub const PIN_CREADO_CON_CODIGO_DEL_DUENO: Fallo = (
    401,
    r#"{"codigo":"sesion_cerrada","mensaje":"Se creó un PIN nuevo para tu cuenta con un código del dueño. Si no fuiste tú, avísale."}"#,
);
pub const BODEGA_LIBERADA: Fallo = (
    401,
    r#"{"codigo":"sesion_cerrada","mensaje":"Esta bodega ya no se puede usar. Habla con el dueño."}"#,
);

// --- Pedidos ---

pub fn vendedor_id(n: u32) -> String {
    format!("5e4dedae-0000-4000-8000-{n:012}")
}

pub fn ruta_vendedor(n: u32) -> String {
    format!("{VENDEDORES}/{}", vendedor_id(n))
}

pub fn ruta_codigo_de(n: u32) -> String {
    format!("{}/codigos-de-pin", ruta_vendedor(n))
}

/// El cuerpo de agregar a alguien, con el PIN del dueño.
pub fn datos_de_vendedor(nombre: &str, celular: &str, pin: &str) -> Value {
    json!({ "nombre": nombre, "celular": celular, "pin": pin })
}

/// Agrega al vendedor `n` con el PIN de siempre del dueño.
pub async fn agregar(
    app: &Router,
    dueno: &str,
    n: u32,
    (nombre, celular): (&str, &str),
) -> Respuesta {
    let cuerpo = datos_de_vendedor(nombre, celular, PIN);
    pedir(app, "PUT", &ruta_vendedor(n), Some(dueno), Some(cuerpo)).await
}

pub async fn dar_codigo(app: &Router, dueno: &str, n: u32) -> Respuesta {
    dar_codigo_con(app, dueno, n, PIN).await
}

pub async fn dar_codigo_con(app: &Router, dueno: &str, n: u32, pin: &str) -> Respuesta {
    let cuerpo = Some(json!({ "pin": pin }));
    pedir(app, "POST", &ruta_codigo_de(n), Some(dueno), cuerpo).await
}

pub async fn quitar(app: &Router, dueno: &str, n: u32) -> Respuesta {
    pedir(app, "DELETE", &ruta_vendedor(n), Some(dueno), None).await
}

pub async fn ver_vendedores(app: &Router, dueno: &str) -> Respuesta {
    pedir(app, "GET", VENDEDORES, Some(dueno), None).await
}

/// Lo que manda la app cuando la persona toca «Salir».
pub async fn salir_del_celular(app: &Router, token: &str) -> Respuesta {
    let ruta = "/v1/sesiones/actual?todas=si";
    pedir(app, "DELETE", ruta, Some(token), None).await
}

/// Los vendedores de una lista, como `nombre|estado`, en su orden.
#[track_caller]
pub fn como_estan(respuesta: &Respuesta) -> Vec<String> {
    let lista = respuesta.json(200);
    let vendedores = lista["vendedores"].as_array().unwrap().iter();
    vendedores
        .map(|v| {
            format!(
                "{}|{}",
                v["nombre"].as_str().unwrap(),
                v["estado"].as_str().unwrap()
            )
        })
        .collect()
}

/// Comprueba la forma de un `VendedorConCodigo`: 12 cifras, que vencen en 24 horas y que el vendedor también lo
/// dice. Da el código y al vendedor sin `codigo_vence`.
#[track_caller]
pub fn con_su_codigo(respuesta: &Respuesta) -> (String, Value) {
    let mut cuerpo = respuesta.json(201);
    let campos: Vec<&String> = cuerpo.as_object().unwrap().keys().collect();
    assert_eq!(campos, ["codigo", "vence", "vendedor"]);
    let codigo = cuerpo["codigo"].as_str().unwrap().to_owned();
    assert!(
        codigo.len() == 12 && codigo.bytes().all(|b| b.is_ascii_digit()),
        "{codigo}"
    );
    let vence = cuerpo["vence"].as_i64().unwrap();
    let falta = vence - reloj();
    assert!(
        (UN_DIA_EN_MS - 60_000..=UN_DIA_EN_MS + 1_000).contains(&falta),
        "vence en {falta} ms"
    );
    let mut vendedor = cuerpo["vendedor"].take();
    let suyo = vendedor.as_object_mut().unwrap().remove("codigo_vence");
    assert_eq!(suyo, Some(json!(vence)));
    (codigo, vendedor)
}

// --- La base ---

impl Prueba {
    /// El vendedor `n` de esa bodega, como queda después de crear su PIN, que es [`PIN`].
    pub async fn con_vendedor(&self, bodega: u32, n: u32, (nombre, celular): (&str, &str)) {
        self.sql(&format!(
            "INSERT INTO usuarios (bodega_id, id, celular, rol, pin_hash, nombre)
             VALUES ('{}', '{}', '{celular}', 'vendedor', '{HASH_DE_PIN}', '{nombre}')",
            bodega_id(bodega),
            vendedor_id(n)
        ))
        .await;
    }

    /// Lo mismo antes de crearlo: sin PIN y sin código.
    pub async fn por_entrar(&self, bodega: u32, n: u32, (nombre, celular): (&str, &str)) {
        self.sql(&format!(
            "INSERT INTO usuarios (bodega_id, id, celular, rol, nombre)
             VALUES ('{}', '{}', '{celular}', 'vendedor', '{nombre}')",
            bodega_id(bodega),
            vendedor_id(n)
        ))
        .await;
    }

    /// Le pone nombre a un vendedor de [`Prueba::vendedor`], y da la ruta con que el dueño le da un código. Sirve
    /// para uno que perdió el acceso.
    pub async fn ruta_de_su_codigo(&self, celular: &str, nombre: &str) -> String {
        let suyo = format!(
            "UPDATE usuarios SET nombre = '{nombre}' WHERE celular = '{celular}' AND rol = 'vendedor'
             RETURNING id::text"
        );
        let id = self.filas(&suyo).await.remove(0);
        format!("{VENDEDORES}/{id}/codigos-de-pin")
    }

    /// Cómo quedó el vendedor `n`: `activo|por el plan|con PIN|con código`.
    pub async fn acceso_de(&self, n: u32) -> String {
        let consulta = format!(
            "SELECT concat_ws('|', activo, por_plan, pin_hash IS NOT NULL,
                              EXISTS (SELECT FROM codigos_de_pin c
                                       WHERE c.bodega_id = u.bodega_id AND c.usuario_id = u.id))
               FROM usuarios u WHERE id = '{}'",
            vendedor_id(n)
        );
        self.filas(&consulta).await.join(" y ")
    }

    /// Las sesiones que ese celular tuvo, por el número de su aparato: `aparato|motivo|si quedó apartada`.
    pub async fn sesiones_de(&self, celular: &str) -> Vec<String> {
        self.filas(&format!(
            "SELECT concat_ws('|', right(s.dispositivo::text, 12)::bigint,
                              coalesce(s.motivo_cierre, '-'), s.apartada_en IS NOT NULL)
               FROM sesiones s JOIN usuarios u ON u.bodega_id = s.bodega_id AND u.id = s.usuario_id
              WHERE u.celular = '{celular}'
              ORDER BY right(s.dispositivo::text, 12)::bigint, s.creada_en, s.id"
        ))
        .await
    }

    /// Lo que quedó anotado de los vendedores: `acción|celular de quien lo hizo|número del vendedor`.
    pub async fn anotado_de_vendedores(&self) -> Vec<String> {
        self.filas(
            "SELECT concat_ws('|', b.accion, u.celular,
                              coalesce(ltrim(right(b.objeto::text, 12), '0'), '-'))
               FROM bitacora b JOIN usuarios u ON u.bodega_id = b.bodega_id AND u.id = b.usuario_id
              WHERE b.accion LIKE 'vendedor%' ORDER BY b.ctid",
        )
        .await
    }

    /// Una sesión abierta de esa persona en el aparato `a`, distinta de las demás de ese aparato. Da su token, que
    /// es `n` en hexadecimal.
    pub async fn abierta_en(&self, celular: &str, a: u32, n: u32) -> String {
        self.sesion(celular, &aparato(a), n).await
    }
}

// --- Cruces ---

/// Un pedido por mandar. La foto no va en JSON.
#[derive(Clone)]
pub struct Encargo {
    pub metodo: &'static str,
    pub ruta: String,
    pub cuerpo: Carga,
}

#[derive(Clone)]
pub enum Carga {
    Nada,
    Json(Value),
    Foto(Vec<u8>),
}

impl Encargo {
    pub fn json(metodo: &'static str, ruta: String, cuerpo: Value) -> Self {
        let cuerpo = Carga::Json(cuerpo);
        Self {
            metodo,
            ruta,
            cuerpo,
        }
    }

    pub fn sin_cuerpo(metodo: &'static str, ruta: String) -> Self {
        let cuerpo = Carga::Nada;
        Self {
            metodo,
            ruta,
            cuerpo,
        }
    }

    pub async fn enviar(&self, app: &Router, token: Option<&str>) -> Respuesta {
        let cuerpo = match &self.cuerpo {
            Carga::Foto(jpeg) => {
                return mandar(app, self.metodo, &self.ruta, token, jpeg.clone()).await;
            }
            Carga::Json(json) => Some(json.clone()),
            Carga::Nada => None,
        };
        pedir(app, self.metodo, &self.ruta, token, cuerpo).await
    }
}

/// Como [`super::pin::en_ese_orden`], con cualquier pedido y sin importar con qué rol espera: toma desde fuera el
/// candado de esas bodegas, manda los dos, el segundo cuando el primero ya está detenido, y lo suelta. Dice si se
/// cruzaron: no, si alguno terminó sin llegar al candado.
pub async fn uno_tras_otro(
    prueba: &Prueba,
    candados: &sqlx::PgPool,
    bodegas: &[u32],
    pedidos: [(Router, Option<String>, Encargo); 2],
) -> ([Respuesta; 2], bool) {
    let mut candado = candados.begin().await.unwrap();
    let cuales: Vec<String> = bodegas
        .iter()
        .map(|n| format!("'{}'", bodega_id(*n)))
        .collect();
    let toma = format!(
        "SELECT id FROM bodegas WHERE id IN ({}) ORDER BY id FOR UPDATE",
        cuales.join(", ")
    );
    sqlx::raw_sql(sqlx::AssertSqlSafe(toma))
        .execute(&mut *candado)
        .await
        .unwrap();
    let mut reloj = RelojDetenido::nuevo();
    let mut juntos: Vec<JoinHandle<Respuesta>> = Vec::new();
    let mut cruzados = true;
    for (app, token, encargo) in pedidos {
        juntos.push(tokio::spawn(async move {
            encargo.enviar(&app, token.as_deref()).await
        }));
        cruzados &= reloj
            .se_detienen_de("mb_%", prueba, juntos.len(), &juntos)
            .await;
    }
    candado.rollback().await.unwrap();
    let respuestas = reloj.hasta_el_ultimo(prueba, juntos).await;
    (respuestas.try_into().ok().unwrap(), cruzados)
}
