use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// Qué salió mal. La app decide con esto; el texto es para la persona.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum CodigoError {
    /// 400: el cuerpo o la dirección no cumplen el contrato.
    PedidoInvalido,
    /// 401: el celular no tiene cuenta o el PIN está errado; no se dice cuál.
    CredencialesInvalidas,
    /// 401: falta el token, no existe, venció o la sesión se cerró.
    SesionCerrada,
    /// 403: al cambiar el PIN, el actual no es ese. La sesión sigue abierta.
    PinActualErrado,
    /// 409: el celular o la bodega ya están registrados.
    CelularRegistrado,
    /// 422.
    NombreInvalido,
    /// 422.
    CelularInvalido,
    /// 422: no son 6 cifras.
    PinInvalido,
    /// 422: está en la lista de RF-083.
    PinFacil,
    /// 422: el PIN nuevo es el mismo de ahora.
    PinIgual,
    /// 422: el nombre de un producto queda vacío o pasa de 60 caracteres.
    NombreDeProductoInvalido,
    /// 422: no es un código de barras de 8, 12 o 13 cifras, o le falla el dígito de control.
    CodigoInvalido,
    /// 422: empieza en 2 y no lo creó esta bodega.
    CodigoDeOtraTienda,
    /// 422: el precio no va de S/ 0.01 a S/ 99 999.99.
    PrecioInvalido,
    /// 404: se quiso editar un producto que esta bodega no tiene.
    ProductoNoExiste,
    /// 409: otro producto de la bodega ya tiene ese código. Va con ese producto.
    CodigoRepetido,
    /// 409: el producto ya no está como lo veía quien lo guarda. Va con el de ahora.
    ProductoCambiado,
    /// 422: la cantidad no es un entero dentro de los topes.
    CantidadInvalida,
    /// 422: con cuánto avisar no va de 1 a 99 999 unidades, o a 9 999 999 gramos.
    MinimoInvalido,
    /// 422: la fecha de vencimiento no va del año 2020 al 2099.
    VencimientoInvalido,
    /// 422: lo pagado, o lo que cuesta, no va de S/ 0.01 a S/ 99 999.99.
    CostoInvalido,
    /// 422: el proveedor queda vacío o pasa de 60 caracteres.
    ProveedorInvalido,
    /// 403: la ruta es solo para el dueño.
    SoloDueno,
    /// 403: la bodega está en «Solo ver». Se mira todo y no se guarda nada nuevo.
    SoloVer,
    /// 409: el stock se movió mientras la persona contaba. Va con el producto de ahora.
    StockCambiado,
    /// 409: el producto ya no se vende por unidad, o por kilo, como decía el pedido. Va con el
    /// producto de ahora.
    FormaCambiada,
    /// 409: ese identificador ya se guardó, con otros datos. Va con el producto de ahora.
    YaGuardado,
    /// 422: la venta está vacía, algo pasa de los topes o se cobraría S/ 0.00.
    VentaInvalida,
    /// 409: ese identificador ya es de otra venta. Queda la primera, sin cambios.
    VentaYaGuardada,
    /// 429: ya llegaron demasiadas ventas hechas en «Solo ver». No se guardó: la app la deja en la cola
    /// y entra al activarse el plan.
    VentasEnEspera,
    /// 404: la bodega no tiene esa venta.
    VentaNoExiste,
    /// 409: otra persona, u otro celular, la anuló antes.
    VentaYaAnulada,
    /// 422: el nombre de un cliente queda vacío o pasa de 40 caracteres.
    NombreDeClienteInvalido,
    /// 404: la bodega no tiene ese cliente.
    ClienteNoExiste,
    /// 409: ese identificador ya es de un cliente con otros datos. Va con el de ahora.
    ClienteYaGuardado,
    /// 409: el cliente ya no está como lo veía quien lo corrige. Va con el de ahora.
    ClienteCambiado,
    /// 422: el monto de un pago no es mayor que cero o, en efectivo, no termina en cero.
    PagoInvalido,
    /// 404: la bodega no tiene ese pago.
    PagoNoExiste,
    /// 409: ese identificador ya es de un pago con otros datos. Va con el cliente como está ahora.
    PagoYaGuardado,
    /// 409: ahora debe menos que lo que se quiere anotar. Va con el cliente como está ahora.
    PagoMayorQueLaDeuda,
    /// 409: el plan no deja entrar otro celular más. Al ingresar va con los que hay.
    TopeDeCelulares,
    /// 404: esa bodega nunca tuvo ese celular.
    CelularNoExiste,
    /// 422: el concepto de un gasto queda vacío o pasa de 40 caracteres.
    ConceptoInvalido,
    /// 422: el monto de un gasto no va de S/ 0.01 a S/ 99 999.99.
    GastoInvalido,
    /// 422: la fecha de un gasto no va del día 1 del mes pasado a hoy.
    FechaInvalida,
    /// 409: ese identificador ya es de un gasto con otros datos. Queda el primero, sin cambios.
    GastoYaGuardado,
    /// 404: la bodega no tiene ese gasto.
    GastoNoExiste,
    /// 404: la bodega no tiene esa compra.
    CompraNoExiste,
    /// 409: esa compra ya se anuló: no se le puede escribir lo pagado.
    CompraAnulada,
    /// 409: esa compra ya dice cuánto se pagó, y no es eso.
    CompraYaCompletada,
    /// 422: no son de 1 a 200 etiquetas, una cantidad es menor que 1 o un producto se repite.
    EtiquetasInvalidas,
    /// 422: no es un JPEG entero de 600 × 600, o pesa más de 153 600 bytes.
    FotoInvalida,
    /// 404: ningún producto de la bodega tiene ahora esa foto.
    FotoNoExiste,
    /// 409: la foto ya no es la que se veía. Va con el producto de ahora.
    FotoCambiada,
    /// 409: la bodega ya tiene 3 000 fotos. Va con el producto de ahora.
    TopeDeFotos,
    /// 503: al disco del servidor le queda poco espacio. Repetir no ayuda.
    SinLugarParaFotos,
    /// 404: el panel pidió una bodega que ya no está.
    BodegaNoExiste,
    /// 409: la bodega ya no está como la veía el administrador. No se cambió nada.
    BodegaCambiada,
    /// 404: esa bodega no tiene esa activación.
    ActivacionNoExiste,
    /// 409: ese identificador ya es de una activación con otros datos. Queda la primera, sin cambios.
    ActivacionYaGuardada,
    /// 422: no son de 1 a 12 meses, o la bodega quedaría pagada a más de 24 meses de hoy.
    MesesInvalidos,
    /// 422: lo que pagó una bodega no va de S/ 0.00 a S/ 99 999.99.
    MontoInvalido,
    /// 401: el código para crear un PIN está errado, venció o ya se usó, o no hay cuenta; no se dice
    /// cuál.
    CodigoDePinErrado,
    /// 409: se liberó el número de esa bodega, y nadie entra con ella.
    BodegaSinDueno,
    /// 409: esa bodega tiene algún pago anotado, aunque esté deshecho. Su número no se libera.
    BodegaActivada,
    /// 422: el nombre de un vendedor queda vacío o pasa de 40 caracteres.
    NombreDeVendedorInvalido,
    /// 404: la bodega no tiene ese vendedor.
    VendedorNoExiste,
    /// 409: ese identificador ya es de un vendedor con otros datos, o sin acceso.
    VendedorYaGuardado,
    /// 409: el plan Básico no lleva vendedores.
    PlanSinVendedores,
    /// 409: ya hay 10 vendedores con acceso.
    TopeDeVendedores,
    /// 409: ese número entra a otra cuenta, de esta bodega o de otra.
    NumeroDeOtraCuenta,
    /// 429: demasiados PIN errados en esta cuenta desde este celular, o en este número desde
    /// celulares que nunca entraron.
    DemasiadosIntentos,
    /// 429: demasiadas sesiones abiertas con el PIN correcto en un día.
    DemasiadosIngresos,
    /// 429: demasiados errores desde una misma conexión.
    ConexionFrenada,
    /// 429: demasiadas bodegas creadas desde una misma conexión.
    RegistrosFrenados,
    /// 429: el administrador, o el dueño, ya creó los códigos de PIN que se permiten en un día.
    DemasiadosCodigos,
    /// 503: la base no responde o algo falló por dentro.
    NoDisponible,
}

/// Cuerpo de toda respuesta de error.
#[derive(Debug, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
pub struct ErrorApi {
    pub codigo: CodigoError,
    /// Texto listo para mostrar.
    pub mensaje: String,
    /// Cuánto falta para poder probar otra vez. Solo en los 429.
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(nullable = false, minimum = 1)]
    pub espera_segundos: Option<u32>,
}
