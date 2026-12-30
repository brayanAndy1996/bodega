//! Errores de la API, con los textos de `contrato/valores.md`.

use std::time::Duration;

use axum::Json;
use axum::extract::rejection::{JsonRejection, PathRejection, QueryRejection};
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use contratos::{
    CelularAbierto, ChoqueCliente, ChoqueProducto, Cliente, CodigoError, ErrorApi, Producto,
    TopeDeCelulares,
};
use datos::{Cierre, NoPuede};

/// Plazo para cada paso con la base. Se cuenta aquí: una base congelada no cumple
/// `statement_timeout`.
pub(crate) const PLAZO_BASE: Duration = Duration::from_millis(2500);

/// Lo que se le responde a la app cuando un pedido no sale bien.
pub(crate) struct Fallo {
    codigo: CodigoError,
    espera_segundos: Option<u32>,
    /// La base no respondió o algo falló por dentro; no es que se agotara la espera.
    pub(crate) interno: bool,
    /// El producto que choca, en los 409 de guardar.
    producto: Option<Box<Producto>>,
    /// Lo mismo con un cliente.
    cliente: Option<Box<Cliente>>,
    /// Los que ocupan los lugares, en el 409 de ingresar.
    celulares: Option<Vec<CelularAbierto>>,
    /// Por qué se cerró, en el 401 `sesion_cerrada`: cambia solo el mensaje.
    cierre: Option<Cierre>,
    /// En lugar del texto de siempre de ese código.
    mensaje: Option<&'static str>,
}

impl From<CodigoError> for Fallo {
    fn from(codigo: CodigoError) -> Self {
        Self {
            codigo,
            espera_segundos: None,
            interno: false,
            producto: None,
            cliente: None,
            celulares: None,
            cierre: None,
            mensaje: None,
        }
    }
}

impl Fallo {
    /// Un 409 de guardar: además del error, va el producto que choca.
    pub(crate) fn choque(codigo: CodigoError, producto: Producto) -> Self {
        Self {
            producto: Some(Box::new(producto)),
            ..codigo.into()
        }
    }

    /// Se quiso quitar una foto que ya no es la del producto.
    pub(crate) fn foto_cambiada_al_quitar(producto: Producto) -> Self {
        Self {
            mensaje: Some("La foto de este producto ya es otra. Mírala antes de quitarla."),
            ..Self::choque(CodigoError::FotoCambiada, producto)
        }
    }

    /// Como [`Fallo::choque`], con un cliente. El mensaje no lleva su nombre.
    pub(crate) fn choque_de_cliente(codigo: CodigoError, cliente: Cliente) -> Self {
        Self {
            cliente: Some(Box::new(cliente)),
            ..codigo.into()
        }
    }

    /// No entra otro celular: van los que hay, para elegir cuál cerrar.
    pub(crate) fn tope(celulares: Vec<CelularAbierto>) -> Self {
        Self {
            celulares: Some(celulares),
            ..CodigoError::TopeDeCelulares.into()
        }
    }

    /// Ese token ya no sirve, y por qué, si hay algo que contar.
    pub(crate) fn sesion_cerrada(cierre: Option<Cierre>) -> Self {
        Self {
            cierre,
            ..CodigoError::SesionCerrada.into()
        }
    }

    /// Una venta hecha cuando ya no se podía vender. Lleva un código que toda app conoce: con uno
    /// nuevo, una sin actualizar la enviaría para siempre.
    pub(crate) fn fuera_de_plazo() -> Self {
        Self {
            mensaje: Some(
                "Esta venta se hizo más de 3 días después de cerrarse la sesión de este celular.",
            ),
            ..CodigoError::VentaInvalida.into()
        }
    }

    /// Lo mismo cuando la bodega ya estaba en «Solo ver», y con el mismo código por lo mismo.
    pub(crate) fn tarde_en_solo_ver() -> Self {
        Self {
            mensaje: Some(
                "Esta venta se hizo más de 3 días después de que tu bodega quedó en «Solo ver». Anótala en tu cuaderno. Si se activa tu plan, toca «Probar otra vez».",
            ),
            ..CodigoError::VentaInvalida.into()
        }
    }

    /// El mismo fallo con el texto del panel, donde se entra con usuario, contraseña y código.
    pub(crate) fn en_el_panel(self) -> Self {
        let mensaje = match self.codigo {
            CodigoError::CredencialesInvalidas => Some(
                "El usuario, la contraseña o el código no son correctos. Cada código sirve una sola vez: espera el siguiente.",
            ),
            CodigoError::SesionCerrada => {
                Some("Vuelve a entrar con tu usuario, tu contraseña y tu código.")
            }
            CodigoError::ConexionFrenada => {
                Some("Hay muchos errores desde tu internet. Por seguridad, hay que esperar.")
            }
            CodigoError::DemasiadosIntentos => Some(
                "El código se escribió mal varias veces. Si no fuiste tú, alguien sabe tu contraseña: crea otra desde el servidor.",
            ),
            _ => self.mensaje,
        };
        Self { mensaje, ..self }
    }

    /// Algo falló por dentro. `que` va al registro y no lleva datos de nadie.
    pub(crate) fn interno(que: &str) -> Self {
        eprintln!("Fallo: {que}");
        Self::ya_anotado()
    }

    /// Como [`Fallo::interno`], cuando otro pedido ya lo escribió en el registro.
    pub(crate) fn ya_anotado() -> Self {
        Self {
            interno: true,
            ..CodigoError::NoDisponible.into()
        }
    }

    /// Un 429: hay que esperar. Los segundos van hacia arriba, para que al cumplirse ya se pueda.
    pub(crate) fn freno(codigo: CodigoError, espera: Duration) -> Self {
        Self {
            espera_segundos: Some((espera.as_secs_f64().ceil() as u32).max(1)),
            ..codigo.into()
        }
    }
}

impl Fallo {
    /// El 429 de liberar números: el mismo código que el de crear códigos, con su texto.
    pub(crate) fn demasiados_numeros(espera: Duration) -> Self {
        Self {
            mensaje: Some("Hoy se liberaron 20 números. Por seguridad, hay que esperar."),
            ..Self::freno(CodigoError::DemasiadosCodigos, espera)
        }
    }
}

impl From<datos::Error> for Fallo {
    fn from(error: datos::Error) -> Self {
        // La base contestó: con un fallo interno se cerraría la fila de esa bodega.
        if datos::es_solo_ver(&error) {
            return CodigoError::SoloVer.into();
        }
        if datos::cambio_el_pin(&error) {
            return CodigoError::PinActualErrado.into();
        }
        match datos::ya_no_puede(&error) {
            Some(NoPuede::SinAcceso(cierre)) => return Self::sesion_cerrada(cierre),
            Some(NoPuede::NoEsDueno) => return CodigoError::SoloDueno.into(),
            None => {}
        }
        Self::interno(&datos::motivo(&error))
    }
}

/// Toda consulta de una ruta pasa por aquí. Al vencer el plazo se abandona, y la transacción
/// que estuviera abierta se deshace.
pub(crate) async fn a_tiempo<T>(
    consulta: impl Future<Output = Result<T, datos::Error>>,
) -> Result<T, Fallo> {
    match tokio::time::timeout(PLAZO_BASE, consulta).await {
        Ok(resultado) => Ok(resultado?),
        Err(_) => Err(Fallo::interno("la base no respondió a tiempo")),
    }
}

// Los rechazos de axum repiten parte de lo enviado: se descartan.
impl From<JsonRejection> for Fallo {
    fn from(_: JsonRejection) -> Self {
        CodigoError::PedidoInvalido.into()
    }
}

impl From<PathRejection> for Fallo {
    fn from(_: PathRejection) -> Self {
        CodigoError::PedidoInvalido.into()
    }
}

impl From<QueryRejection> for Fallo {
    fn from(_: QueryRejection) -> Self {
        CodigoError::PedidoInvalido.into()
    }
}

impl IntoResponse for Fallo {
    fn into_response(self) -> Response {
        use CodigoError as C;

        let (estado, mensaje) = match self.codigo {
            C::PedidoInvalido => (
                StatusCode::BAD_REQUEST,
                "La app envió algo que el servidor no entiende. Actualiza la app.",
            ),
            C::CredencialesInvalidas => (
                StatusCode::UNAUTHORIZED,
                "El celular o el PIN no son correctos.",
            ),
            C::SesionCerrada => (
                StatusCode::UNAUTHORIZED,
                match self.cierre {
                    Some(Cierre::OtroCelular) => {
                        "Entraron con tu cuenta desde otro celular. Tu plan permite usar uno a la vez."
                    }
                    Some(Cierre::Dueno) => "El dueño cerró la sesión de este celular.",
                    Some(Cierre::CambioDePlan) => {
                        "Tu plan ahora permite usar un solo celular. Para usar este, entra otra vez."
                    }
                    Some(Cierre::PlanSinVendedores) => {
                        "La bodega cambió de plan y sus vendedores ya no pueden entrar. Habla con el dueño."
                    }
                    Some(Cierre::PinRestablecido) => {
                        "Se creó un PIN nuevo para tu cuenta con un código del administrador. Si no fuiste tú, escríbele."
                    }
                    Some(Cierre::NumeroLiberado) => {
                        "Este número es de otra persona y ya no entra a esta bodega. Crea la tuya con tu propio número."
                    }
                    Some(Cierre::PinDeVendedor) => {
                        "Se creó un PIN nuevo para tu cuenta con un código del dueño. Si no fuiste tú, avísale."
                    }
                    Some(Cierre::BodegaLiberada) => {
                        "Esta bodega ya no se puede usar. Habla con el dueño."
                    }
                    Some(Cierre::Retirado) => "El dueño de la bodega te quitó el acceso.",
                    None => "Vuelve a entrar con tu celular y tu PIN.",
                },
            ),
            C::PinActualErrado => (
                StatusCode::FORBIDDEN,
                "Ese no es tu PIN de ahora. Prueba otra vez.",
            ),
            C::CelularRegistrado => (
                StatusCode::CONFLICT,
                "Ese celular ya tiene una cuenta. Toca «Ya tengo cuenta».",
            ),
            C::NombreInvalido => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "Escribe el nombre de tu bodega, con 40 letras como máximo.",
            ),
            C::CelularInvalido => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "Escribe un celular de 9 números que empiece en 9.",
            ),
            C::PinInvalido => (StatusCode::UNPROCESSABLE_ENTITY, "El PIN tiene 6 números."),
            C::PinFacil => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "Ese PIN es fácil de adivinar. Elige otro.",
            ),
            C::PinIgual => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "El PIN nuevo es igual al de ahora. Elige otro.",
            ),
            C::DemasiadosIngresos => (StatusCode::TOO_MANY_REQUESTS, "Entraste muchas veces hoy."),
            C::DemasiadosIntentos => (
                StatusCode::TOO_MANY_REQUESTS,
                "El PIN se escribió mal varias veces. Por seguridad, hay que esperar.",
            ),
            C::ConexionFrenada => (
                StatusCode::TOO_MANY_REQUESTS,
                "Hay muchos errores desde tu internet. Cambia de wifi a datos, o de datos a wifi, y prueba de nuevo.",
            ),
            C::RegistrosFrenados => (
                StatusCode::TOO_MANY_REQUESTS,
                "Hoy se crearon muchas bodegas desde tu internet. Cambia de wifi a datos, o de datos a wifi, y prueba de nuevo.",
            ),
            C::NombreDeProductoInvalido => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "Escribe el nombre del producto con letras o números, 60 como máximo.",
            ),
            C::CodigoInvalido => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "Ese código está incompleto o tiene un número mal. Revísalo, o déjalo vacío y la app crea uno.",
            ),
            C::CodigoDeOtraTienda => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "Ese código lo puso otra tienda y puede repetirse. Déjalo vacío y la app crea uno.",
            ),
            C::PrecioInvalido => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "El precio va de S/ 0.01 a S/ 99999.99.",
            ),
            C::ProductoNoExiste => (
                StatusCode::NOT_FOUND,
                "Ese producto ya no está en tu bodega.",
            ),
            C::CodigoRepetido => (
                StatusCode::CONFLICT,
                "Otro de tus productos ya tiene ese código.",
            ),
            C::ProductoCambiado => (
                StatusCode::CONFLICT,
                "Este producto cambió mientras lo escribías. Si guardas otra vez, queda lo que escribiste.",
            ),
            C::CantidadInvalida => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "Esa cantidad no sirve o es muy grande. Revísala.",
            ),
            C::MinimoInvalido => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "Esa cantidad para avisarte no sirve o es muy grande. Revísala, o déjala vacía.",
            ),
            C::VencimientoInvalido => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "Revisa la fecha de vencimiento: el año va de 2020 a 2099.",
            ),
            C::CostoInvalido => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "Lo que pagaste va de S/ 0.01 a S/ 99999.99. Si no lo sabes, déjalo vacío.",
            ),
            C::ProveedorInvalido => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "Escribe el proveedor con letras o números, 60 como máximo, o déjalo vacío.",
            ),
            C::SoloDueno => (StatusCode::FORBIDDEN, "Eso solo lo puede ver el dueño."),
            C::SoloVer => (
                StatusCode::FORBIDDEN,
                "Tu bodega está en «Solo ver»: puedes mirar todo, pero no anotar nada nuevo.",
            ),
            C::StockCambiado => (
                StatusCode::CONFLICT,
                "El stock cambió mientras contabas. Revisa tu cuenta y guarda otra vez.",
            ),
            C::FormaCambiada => (
                StatusCode::CONFLICT,
                "Este producto ahora se vende de otra forma. Escribe la cantidad otra vez.",
            ),
            C::YaGuardado => (
                StatusCode::CONFLICT,
                "Esto ya se había guardado antes de que lo cambiaras. Si está mal, toca «Corregir».",
            ),
            C::VentaInvalida => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "Esta venta está vacía, es muy grande o quedaría en S/ 0.00.",
            ),
            C::VentaYaGuardada => (
                StatusCode::CONFLICT,
                "Esta venta ya se había guardado con otros datos. Vale la primera.",
            ),
            C::VentasEnEspera => (
                StatusCode::TOO_MANY_REQUESTS,
                "Hay muchas ventas por entrar. Siguen guardadas en este celular y entrarán cuando se active el plan.",
            ),
            C::VentaNoExiste => (StatusCode::NOT_FOUND, "Esa venta no está en tus cuentas."),
            C::VentaYaAnulada => (
                StatusCode::CONFLICT,
                "Esta venta ya estaba anulada. Antes de devolver el dinero, pregunta si ya se devolvió.",
            ),
            C::NombreDeClienteInvalido => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "Escribe el nombre del cliente con letras o números, 40 como máximo.",
            ),
            C::ClienteNoExiste => (StatusCode::NOT_FOUND, "Ese cliente no está en tu bodega."),
            C::ClienteYaGuardado => (
                StatusCode::CONFLICT,
                "Este cliente ya se había guardado con otros datos. Quedaron los primeros.",
            ),
            C::ClienteCambiado => (
                StatusCode::CONFLICT,
                "Este cliente cambió mientras lo escribías. Si guardas otra vez, queda lo que escribiste.",
            ),
            C::PagoInvalido => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "Escribe cuánto te pagó. En efectivo, sin céntimos sueltos: S/ 8.50, no S/ 8.57.",
            ),
            C::PagoNoExiste => (StatusCode::NOT_FOUND, "Ese pago no está en tu bodega."),
            C::PagoYaGuardado => (
                StatusCode::CONFLICT,
                "El pago que tocaste antes sí se anotó. Revisa la cuenta antes de anotar otro.",
            ),
            C::PagoMayorQueLaDeuda => (
                StatusCode::CONFLICT,
                "Ahora debe menos que eso. Mira cuánto debe y anota el pago otra vez.",
            ),
            C::TopeDeCelulares => (
                StatusCode::CONFLICT,
                "Tu bodega ya usa todos los celulares que permite su plan. Para entrar en este, hay que cerrar uno.",
            ),
            C::CelularNoExiste => (StatusCode::NOT_FOUND, "Ese celular ya no está en tu lista."),
            C::ConceptoInvalido => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "Escribe en qué gastaste, con letras o números, 40 como máximo.",
            ),
            C::GastoInvalido => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "El monto va de S/ 0.01 a S/ 99999.99.",
            ),
            C::FechaInvalida => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "Elige un día de este mes o del mes pasado, hasta hoy.",
            ),
            C::GastoYaGuardado => (
                StatusCode::CONFLICT,
                "Ese gasto ya se había anotado con otros datos. Míralo en tu lista.",
            ),
            C::GastoNoExiste => (StatusCode::NOT_FOUND, "Ese gasto no está en tus cuentas."),
            C::CompraNoExiste => (StatusCode::NOT_FOUND, "Esa compra no está en tus cuentas."),
            C::CompraAnulada => (StatusCode::CONFLICT, "Esa compra ya está anulada."),
            C::CompraYaCompletada => (
                StatusCode::CONFLICT,
                "Esa compra ya dice cuánto pagaste. Si está mal, anúlala y anótala otra vez.",
            ),
            C::EtiquetasInvalidas => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "Puedes hacer de 1 a 200 etiquetas por vez.",
            ),
            C::FotoInvalida => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "Esa foto no sirve. Toma otra o elige otra.",
            ),
            C::FotoNoExiste => (StatusCode::NOT_FOUND, "Esa foto ya no está."),
            C::FotoCambiada => (
                StatusCode::CONFLICT,
                "La foto de este producto cambió mientras elegías la tuya. Si guardas otra vez, queda la tuya.",
            ),
            C::TopeDeFotos => (
                StatusCode::CONFLICT,
                "Tu bodega ya tiene 3000 fotos. Quita una para poner otra.",
            ),
            C::SinLugarParaFotos => (
                StatusCode::SERVICE_UNAVAILABLE,
                "Por ahora no se pueden guardar más fotos.",
            ),
            C::BodegaNoExiste => (StatusCode::NOT_FOUND, "Esa bodega ya no está."),
            C::BodegaCambiada => (
                StatusCode::CONFLICT,
                "Esta bodega cambió mientras la mirabas. Revisa cómo está y hazlo otra vez si hace falta.",
            ),
            C::ActivacionNoExiste => (StatusCode::NOT_FOUND, "Ese pago no está en esta bodega."),
            C::ActivacionYaGuardada => (
                StatusCode::CONFLICT,
                "Este pago ya se había guardado con otros datos. Vale el primero.",
            ),
            C::MesesInvalidos => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "Elige de 1 a 12 meses. Una bodega no puede quedar pagada a más de 24 meses de hoy.",
            ),
            C::MontoInvalido => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "El monto va de S/ 0.00 a S/ 99999.99.",
            ),
            C::CodigoDePinErrado => (
                StatusCode::UNAUTHORIZED,
                "Ese código no sirve: está mal escrito, venció o ya se usó. Si ya creaste tu PIN nuevo, entra con él.",
            ),
            C::BodegaSinDueno => (
                StatusCode::CONFLICT,
                "El número de esta bodega se liberó. Nadie entra con ella.",
            ),
            C::BodegaActivada => (
                StatusCode::CONFLICT,
                "Esta bodega ya tuvo un pago anotado. Su número no se puede liberar.",
            ),
            C::DemasiadosCodigos => (
                StatusCode::TOO_MANY_REQUESTS,
                "Hoy se crearon 20 códigos. Por seguridad, hay que esperar.",
            ),
            C::NombreDeVendedorInvalido => (
                StatusCode::UNPROCESSABLE_ENTITY,
                "Escribe el nombre del vendedor con letras o números, 40 como máximo.",
            ),
            C::VendedorNoExiste => (StatusCode::NOT_FOUND, "Ese vendedor no está en tu bodega."),
            C::VendedorYaGuardado => (
                StatusCode::CONFLICT,
                "Ese vendedor ya se había guardado. Míralo en tu lista.",
            ),
            C::PlanSinVendedores => (
                StatusCode::CONFLICT,
                "Tu plan Básico no incluye vendedores.",
            ),
            C::TopeDeVendedores => (
                StatusCode::CONFLICT,
                "Ya tienes 10 vendedores con acceso. Quítaselo a uno que ya no trabaje.",
            ),
            C::NumeroDeOtraCuenta => (
                StatusCode::CONFLICT,
                "Ese número ya tiene cuenta en Mi Bodega. Usa otro, o que su otra bodega le quite primero el acceso.",
            ),
            C::NoDisponible => (
                StatusCode::SERVICE_UNAVAILABLE,
                "El servidor no responde. Prueba de nuevo en un minuto.",
            ),
        };
        let codigo = self.codigo;
        let mensaje = self.mensaje.unwrap_or(mensaje).to_owned();
        if let Some(celulares) = self.celulares {
            let cuerpo = TopeDeCelulares {
                codigo,
                mensaje,
                celulares,
            };
            return (estado, Json(cuerpo)).into_response();
        }
        if let Some(cliente) = self.cliente {
            let cuerpo = ChoqueCliente {
                codigo,
                mensaje,
                cliente: *cliente,
            };
            return (estado, Json(cuerpo)).into_response();
        }
        match self.producto {
            Some(producto) => {
                let cuerpo = ChoqueProducto {
                    codigo,
                    mensaje,
                    producto: *producto,
                };
                (estado, Json(cuerpo)).into_response()
            }
            None => {
                let cuerpo = ErrorApi {
                    codigo,
                    mensaje,
                    espera_segundos: self.espera_segundos,
                };
                (estado, Json(cuerpo)).into_response()
            }
        }
    }
}
