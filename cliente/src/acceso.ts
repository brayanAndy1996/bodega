import type { components } from './esquema';
import { crearCliente } from './index';

export type Registro = components['schemas']['Registro'];
export type Ingreso = components['schemas']['Ingreso'];
export type CambioPin = components['schemas']['CambioPin'];
export type Ayuda = components['schemas']['Ayuda'];
export type PinConCodigo = components['schemas']['PinConCodigo'];
export type PinCreado = components['schemas']['PinCreado'];
export type Rol = components['schemas']['Rol'];
/** Una guardada antes de que hubiera vendedores no dice el `rol`: es de un dueño. */
export type SesionAbierta = Omit<components['schemas']['SesionAbierta'], 'rol'> & { rol?: Rol };
export type Producto = components['schemas']['Producto'];
export type DatosProducto = components['schemas']['DatosProducto'];
export type ListaProductos = components['schemas']['ListaProductos'];
export type Costo = components['schemas']['Costo'];
export type ProductoDueno = components['schemas']['ProductoDueno'];
export type DatosProductoDueno = components['schemas']['DatosProductoDueno'];
export type DatosLlegadaDueno = components['schemas']['DatosLlegadaDueno'];
export type DatosCorreccion = components['schemas']['DatosCorreccion'];
export type MotivoCorreccion = components['schemas']['MotivoCorreccion'];
export type DatosVenta = components['schemas']['DatosVenta'];
export type LineaDeVenta = components['schemas']['LineaDeVenta'];
export type Pago = components['schemas']['Pago'];
export type VentaGuardada = components['schemas']['VentaGuardada'];
export type VentasDelDia = components['schemas']['VentasDelDia'];
export type VentaDeLista = components['schemas']['VentaDeLista'];
export type VentaDetalle = components['schemas']['VentaDetalle'];
export type VentaAnulada = components['schemas']['VentaAnulada'];
export type CodigoError = components['schemas']['CodigoError'];
export type Saldo = components['schemas']['Saldo'];
export type Cliente = components['schemas']['Cliente'];
export type ListaClientes = components['schemas']['ListaClientes'];
export type DatosCliente = components['schemas']['DatosCliente'];
export type DatosClienteDueno = components['schemas']['DatosClienteDueno'];
export type ChoqueCliente = components['schemas']['ChoqueCliente'];
export type CuentaCliente = components['schemas']['CuentaCliente'];
export type MovimientoDeCuenta = components['schemas']['MovimientoDeCuenta'];
export type TipoDeMovimiento = components['schemas']['TipoDeMovimiento'];
export type MedioDeCobro = components['schemas']['MedioDeCobro'];
export type DatosPago = components['schemas']['DatosPago'];
export type PagoGuardado = components['schemas']['PagoGuardado'];
export type AnularPago = components['schemas']['AnularPago'];
export type CelularAbierto = components['schemas']['CelularAbierto'];
export type CelularesAbiertos = components['schemas']['CelularesAbiertos'];
export type TopeDeCelulares = components['schemas']['TopeDeCelulares'];
export type VentasMarcadas = components['schemas']['VentasMarcadas'];
export type VentaMarcada = components['schemas']['VentaMarcada'];
export type Motivo = components['schemas']['Motivo'];
export type Revisadas = components['schemas']['Revisadas'];
export type Resumen = components['schemas']['Resumen'];
export type Periodo = components['schemas']['Periodo'];
export type MasVendido = components['schemas']['MasVendido'];
export type ResumenDueno = components['schemas']['ResumenDueno'];
export type Ganancia = components['schemas']['Ganancia'];
export type Gasto = components['schemas']['Gasto'];
export type DatosGasto = components['schemas']['DatosGasto'];
export type GastosDelMes = components['schemas']['GastosDelMes'];
export type Compra = components['schemas']['Compra'];
export type ComprasDelMes = components['schemas']['ComprasDelMes'];
export type PedidoEtiquetas = components['schemas']['PedidoEtiquetas'];
export type TamanoEtiquetas = components['schemas']['TamanoEtiquetas'];
export type NombreEncontrado = components['schemas']['NombreEncontrado'];
export type MiSuscripcion = components['schemas']['MiSuscripcion'];
export type Vendedor = components['schemas']['Vendedor'];
export type EstadoDeVendedor = components['schemas']['EstadoDeVendedor'];
export type ListaVendedores = components['schemas']['ListaVendedores'];
export type DatosVendedor = components['schemas']['DatosVendedor'];
export type ConfirmaConPin = components['schemas']['ConfirmaConPin'];
export type VendedorConCodigo = components['schemas']['VendedorConCodigo'];
export type DatosDeCompra = components['schemas']['DatosDeCompra'];
export type CompraAnulada = components['schemas']['CompraAnulada'];
export type DatosLlegada = components['schemas']['DatosLlegada'];

export type Resultado<T> =
  | {
      estado: 'listo';
      datos: T;
      /** Ese identificador ya se había anotado: esta vez no sumó ni corrigió nada. */
      repetido?: true;
    }
  | {
      estado: 'rechazado';
      codigo: CodigoError;
      mensaje: string;
      esperaSegundos?: number;
      /** Solo en los 409 que lo traen: el producto con el que choca, como está ahora. */
      producto?: Producto;
      /** Lo mismo al guardar un cliente. */
      cliente?: Cliente;
      /** Solo con `tope_de_celulares`: los que puede cerrar para entrar; vacío si no es el dueño. */
      celulares?: CelularAbierto[];
    }
  | { estado: 'sin_conexion' };

/** Lo que se le dice a la persona sin respuesta, o con una que no cumple el contrato. */
export const SIN_CONEXION =
  'No hay conexión con el servidor. Revisa tu internet y prueba de nuevo.';

const ESPERA_MAXIMA_MS = 10_000;

// El tipo obliga a que estén todos los códigos del contrato, y ninguno más.
const CODIGOS: Record<CodigoError, true> = {
  pedido_invalido: true,
  credenciales_invalidas: true,
  sesion_cerrada: true,
  celular_registrado: true,
  nombre_invalido: true,
  celular_invalido: true,
  pin_invalido: true,
  pin_facil: true,
  pin_actual_errado: true,
  pin_igual: true,
  nombre_de_producto_invalido: true,
  codigo_invalido: true,
  codigo_de_otra_tienda: true,
  precio_invalido: true,
  producto_no_existe: true,
  codigo_repetido: true,
  producto_cambiado: true,
  demasiados_intentos: true,
  demasiados_ingresos: true,
  conexion_frenada: true,
  registros_frenados: true,
  no_disponible: true,
  cantidad_invalida: true,
  minimo_invalido: true,
  vencimiento_invalido: true,
  costo_invalido: true,
  proveedor_invalido: true,
  solo_dueno: true,
  stock_cambiado: true,
  forma_cambiada: true,
  ya_guardado: true,
  venta_invalida: true,
  solo_ver: true,
  ventas_en_espera: true,
  venta_ya_guardada: true,
  venta_no_existe: true,
  venta_ya_anulada: true,
  nombre_de_cliente_invalido: true,
  cliente_no_existe: true,
  cliente_ya_guardado: true,
  cliente_cambiado: true,
  pago_invalido: true,
  pago_no_existe: true,
  pago_ya_guardado: true,
  pago_mayor_que_la_deuda: true,
  tope_de_celulares: true,
  celular_no_existe: true,
  concepto_invalido: true,
  gasto_invalido: true,
  fecha_invalida: true,
  gasto_ya_guardado: true,
  gasto_no_existe: true,
  compra_no_existe: true,
  compra_anulada: true,
  compra_ya_completada: true,
  etiquetas_invalidas: true,
  foto_invalida: true,
  foto_no_existe: true,
  foto_cambiada: true,
  tope_de_fotos: true,
  sin_lugar_para_fotos: true,
  bodega_no_existe: true,
  bodega_cambiada: true,
  activacion_no_existe: true,
  activacion_ya_guardada: true,
  meses_invalidos: true,
  monto_invalido: true,
  codigo_de_pin_errado: true,
  bodega_sin_dueno: true,
  bodega_activada: true,
  demasiados_codigos: true,
  nombre_de_vendedor_invalido: true,
  vendedor_no_existe: true,
  vendedor_ya_guardado: true,
  plan_sin_vendedores: true,
  tope_de_vendedores: true,
  numero_de_otra_cuenta: true,
};

type Respuesta = { data?: unknown; error?: unknown; response: Response };

/** Contestó algo que no está en el contrato. */
type Inesperada = { estado: 'inesperada' };

/** Nunca lanza, ni deja en el resultado nada de lo que se envió. */
async function pedirAlServidor<T>(
  enviar: (signal: AbortSignal) => Promise<Respuesta>,
  exitos: number[],
  leer: (cuerpo: unknown) => T | undefined,
  /** El 200 quiere decir «ya estaba». Al guardar un producto no: ahí también es haberlo cambiado. */
  repite = false,
  /** Como cuál vale un código que no está en el contrato. Sin decirlo, la respuesta es inesperada. */
  siNoSeConoce?: (status: number) => CodigoError | undefined,
): Promise<Resultado<T> | Inesperada> {
  const corte = new AbortController();
  const reloj = setTimeout(() => corte.abort(), ESPERA_MAXIMA_MS);
  try {
    const { data, error, response } = await enviar(corte.signal);
    if (exitos.includes(response.status)) {
      const datos = leer(data);
      if (datos !== undefined) {
        const repetido = repite && response.status === 200;
        return { estado: 'listo', datos, ...(repetido ? { repetido } : {}) };
      }
    } else if (!response.ok && esObjeto(error)) {
      const { codigo: suyo, mensaje, producto, cliente, celulares } = error;
      const nuevo = typeof suyo === 'string' && siNoSeConoce?.(response.status);
      const codigo = esCodigo(suyo) ? suyo : nuevo;
      if (codigo && typeof mensaje === 'string') {
        const espera = error.espera_segundos;
        return {
          estado: 'rechazado',
          codigo,
          mensaje,
          ...(esEspera(espera) ? { esperaSegundos: espera } : {}),
          ...(response.status === 409 && esProducto(producto) ? { producto } : {}),
          ...(response.status === 409 && esCliente(cliente) ? { cliente } : {}),
          ...(response.status === 409 && codigo === 'tope_de_celulares'
            ? { celulares: sonCelulares(celulares) ? celulares : [] }
            : {}),
        };
      }
    }
    return { estado: 'inesperada' };
  } catch (error) {
    // Llegó una respuesta, pero no era JSON: una página web, por ejemplo.
    const otroFormato = esObjeto(error) && error.name === 'SyntaxError';
    return { estado: otroFormato ? 'inesperada' : 'sin_conexion' };
  } finally {
    clearTimeout(reloj);
  }
}

let avisarSoloVer = () => {};

/** Qué hacer cuando el servidor no deja anotar porque la bodega está en «Solo ver». */
export function alNoDejarAnotar(hacer: () => void) {
  avisarSoloVer = hacer;
}

/** Para la persona, una respuesta inesperada es lo mismo que no tener conexión. */
export async function pedir<T>(
  ...pedido: Parameters<typeof pedirAlServidor<T>>
): Promise<Resultado<T>> {
  const resultado = await pedirAlServidor(...pedido);
  if (resultado.estado === 'rechazado' && resultado.codigo === 'solo_ver') avisarSoloVer();
  return resultado.estado === 'inesperada' ? { estado: 'sin_conexion' } : resultado;
}

export const esObjeto = (v: unknown): v is Record<string, unknown> =>
  typeof v === 'object' && v !== null;

const esEspera = (v: unknown): v is number => Number.isSafeInteger(v) && (v as number) > 0;

const esCodigo = (v: unknown): v is CodigoError =>
  typeof v === 'string' && Object.hasOwn(CODIGOS, v);

function leerSesion(cuerpo: unknown): SesionAbierta | undefined {
  if (!esObjeto(cuerpo)) return undefined;
  const { token, bodega } = cuerpo;
  if (typeof token !== 'string' || !esObjeto(bodega)) return undefined;
  if (typeof bodega.id !== 'string' || typeof bodega.nombre !== 'string') return undefined;
  return cuerpo as SesionAbierta;
}

function esProducto(v: unknown): v is Producto {
  return (
    esObjeto(v) &&
    typeof v.id === 'string' &&
    typeof v.codigo === 'string' &&
    typeof v.nombre === 'string' &&
    (v.se_vende_por === 'unidad' || v.se_vende_por === 'kilo') &&
    Number.isSafeInteger(v.precio) &&
    (v.precio as number) >= 0 &&
    Number.isSafeInteger(v.stock) &&
    typeof v.contado === 'boolean' &&
    Number.isSafeInteger(v.version) &&
    Number.isSafeInteger(v.edicion) &&
    // Los tres pueden faltar: un producto sin ellos, o de un servidor anterior.
    (v.minimo == null || Number.isSafeInteger(v.minimo)) &&
    (v.foto == null || typeof v.foto === 'string') &&
    esDiaONada(v.vence)
  );
}

function esCelular(v: unknown): v is CelularAbierto {
  return (
    esObjeto(v) &&
    typeof v.id === 'string' &&
    (v.modelo == null || typeof v.modelo === 'string') &&
    (v.persona == null || typeof v.persona === 'string') &&
    esEntero(v.entro) &&
    esEntero(v.usado) &&
    typeof v.este === 'boolean'
  );
}

const sonCelulares = (v: unknown): v is CelularAbierto[] => Array.isArray(v) && v.every(esCelular);

function leerCelulares(cuerpo: unknown): CelularesAbiertos | undefined {
  if (!esObjeto(cuerpo) || !sonCelulares(cuerpo.celulares) || !esEntero(cuerpo.tope)) {
    return undefined;
  }
  return cuerpo as CelularesAbiertos;
}

function esCosto(v: unknown): v is Costo {
  return (
    esObjeto(v) &&
    Number.isSafeInteger(v.pagado) &&
    (v.pagado as number) >= 0 &&
    Number.isSafeInteger(v.cantidad) &&
    (v.cantidad as number) > 0
  );
}

function leerLista(cuerpo: unknown): ListaProductos | undefined {
  if (!esObjeto(cuerpo) || !Array.isArray(cuerpo.productos)) return undefined;
  const { productos, hay_mas } = cuerpo as { productos: unknown[]; hay_mas: unknown };
  // Un servidor anterior no lo dice.
  const solo_ver = cuerpo.solo_ver ?? false;
  if (typeof hay_mas !== 'boolean' || typeof solo_ver !== 'boolean') return undefined;
  return productos.every(esProducto) ? { productos, hay_mas, solo_ver } : undefined;
}

const leerBytes = (cuerpo: unknown) =>
  esObjeto(cuerpo) && typeof cuerpo.byteLength === 'number'
    ? new Uint8Array(cuerpo as unknown as ArrayBuffer)
    : undefined;

const leerProducto = (cuerpo: unknown) => (esProducto(cuerpo) ? cuerpo : undefined);

function leerProductoDueno(cuerpo: unknown): ProductoDueno | undefined {
  if (!esObjeto(cuerpo) || !esProducto(cuerpo.producto)) return undefined;
  // Sin `costo`, o en `null`, todavía no se sabe.
  if (cuerpo.costo != null && !esCosto(cuerpo.costo)) return undefined;
  return cuerpo as ProductoDueno;
}

/** Los dos campos que pueden faltar llegan vacíos, en `null` o sin venir. */
function esCliente(v: unknown): v is Cliente {
  return (
    esObjeto(v) &&
    typeof v.id === 'string' &&
    typeof v.nombre === 'string' &&
    (v.celular == null || typeof v.celular === 'string') &&
    [v.deuda, v.version, v.edicion].every(esEntero) &&
    (v.ultima_vez == null || esEntero(v.ultima_vez))
  );
}

function leerClientes(cuerpo: unknown): ListaClientes | undefined {
  if (!esObjeto(cuerpo) || !Array.isArray(cuerpo.clientes)) return undefined;
  const { clientes, hay_mas } = cuerpo as { clientes: unknown[]; hay_mas: unknown };
  if (typeof hay_mas !== 'boolean' || !clientes.every(esCliente)) return undefined;
  return { clientes, hay_mas };
}

/** El de ese `id`: a otra persona no se le puede cargar nada de esta. */
const leerCliente = (id: string, cuerpo: unknown) =>
  esCliente(cuerpo) && cuerpo.id === id ? cuerpo : undefined;

const esMovimiento = (v: unknown): v is MovimientoDeCuenta =>
  esObjeto(v) &&
  typeof v.id === 'string' &&
  typeof v.tipo === 'string' &&
  esEntero(v.hora) &&
  esEntero(v.cambio) &&
  (v.venta_id == null || typeof v.venta_id === 'string') &&
  // Un medio nuevo no deja sin cuenta a una app anterior.
  (v.medio == null || typeof v.medio === 'string') &&
  esEntero(v.redondeo) &&
  (v.anulado == null || esEntero(v.anulado));

/** El de ese `id`, con la deuda de su cliente. */
function leerPago(id: string, cuerpo: unknown): PagoGuardado | undefined {
  if (!esObjeto(cuerpo) || !esMovimiento(cuerpo.pago) || !esCliente(cuerpo.cliente)) {
    return undefined;
  }
  const { pago } = cuerpo;
  return pago.id === id && pago.tipo === 'pago' ? (cuerpo as PagoGuardado) : undefined;
}

/** El de esa persona: el de otra no dice nada de este. */
function leerRegistrado(clienteId: string, id: string, cuerpo: unknown): PagoGuardado | undefined {
  const guardado = leerPago(id, cuerpo);
  return guardado?.cliente.id === clienteId ? guardado : undefined;
}

/** Si no dice cuándo se anuló, no lo está. */
function leerPagoAnulado(id: string, cuerpo: unknown): PagoGuardado | undefined {
  const guardado = leerPago(id, cuerpo);
  return guardado?.pago.anulado == null ? undefined : guardado;
}

function leerCuenta(id: string, cuerpo: unknown): CuentaCliente | undefined {
  if (!esObjeto(cuerpo) || !leerCliente(id, cuerpo.cliente)) return undefined;
  const { movimientos, hay_mas } = cuerpo;
  const bien =
    Array.isArray(movimientos) && movimientos.every(esMovimiento) && typeof hay_mas === 'boolean';
  return bien ? (cuerpo as CuentaCliente) : undefined;
}

/**
 * La de esa venta: una de otra no dice nada de esta. Un fiado trae a quien se le fió, menos con la
 * sesión cerrada: también entró, y la deuda llegará con la lista.
 */
function leerVenta(id: string, pago: Pago, cuerpo: unknown): VentaGuardada | undefined {
  if (!esObjeto(cuerpo) || cuerpo.id !== id) return undefined;
  const { cliente } = cuerpo;
  if (pago.medio === 'fiado' && cliente != null && !leerCliente(pago.cliente_id, cliente)) {
    return undefined;
  }
  if (!Number.isSafeInteger(cuerpo.total) || !Array.isArray(cuerpo.productos)) return undefined;
  return cuerpo.productos.every(esProducto) ? (cuerpo as VentaGuardada) : undefined;
}

export const esEntero = (v: unknown) => Number.isSafeInteger(v);

function esVentaDeLista(v: unknown): v is VentaDeLista {
  return (
    esObjeto(v) &&
    typeof v.id === 'string' &&
    esEntero(v.hora) &&
    typeof v.primero === 'string' &&
    esEntero(v.lineas) &&
    // Un medio de pago nuevo no deja sin lista a una app anterior.
    typeof v.medio === 'string' &&
    esEntero(v.total) &&
    typeof v.anulada === 'boolean'
  );
}

/** `null`, o sin el campo: no hay. */
const esDiaONada = (v: unknown) => v == null || typeof v === 'string';

function leerVentasDelDia(cuerpo: unknown): VentasDelDia | undefined {
  if (!esObjeto(cuerpo)) return undefined;
  const { dia, hoy, anterior, siguiente, suma, ventas, hay_mas } = cuerpo;
  const bien =
    typeof dia === 'string' &&
    typeof hoy === 'string' &&
    esDiaONada(anterior) &&
    esDiaONada(siguiente) &&
    esObjeto(suma) &&
    [suma.ventas, suma.vendido, suma.anuladas, suma.anulado].every(esEntero) &&
    Array.isArray(ventas) &&
    ventas.every(esVentaDeLista) &&
    typeof hay_mas === 'boolean';
  return bien ? (cuerpo as VentasDelDia) : undefined;
}

const esForma = (v: unknown) => v === 'unidad' || v === 'kilo';

/** Los productos de un motivo, cada uno con su nombre y esos campos. */
const conProductos = (
  { productos, mas }: Record<string, unknown>,
  esUno: (producto: Record<string, unknown>) => boolean,
) =>
  esEntero(mas) &&
  Array.isArray(productos) &&
  productos.every((p) => esObjeto(p) && typeof p.nombre === 'string' && esUno(p));

function esMotivo(v: unknown): v is Motivo {
  if (!esObjeto(v)) return false;
  switch (v.motivo) {
    case 'tras_un_cierre':
      return esEntero(v.cierre) && typeof v.despues === 'boolean';
    case 'hora_corregida':
      return esEntero(v.hora_celular);
    case 'total_distinto':
      return esEntero(v.declarado);
    case 'precio_distinto':
      return conProductos(
        v,
        (p) => esForma(p.se_vende_por) && esEntero(p.cobrado) && esEntero(p.catalogo),
      );
    case 'forma_cambiada':
      return conProductos(v, (p) => esForma(p.se_vendio_por));
    case 'llego_tras_contar':
      return conProductos(v, (p) => esForma(p.se_vende_por) && esEntero(p.cantidad));
    default:
      // Uno nuevo no deja sin lista a una app anterior.
      return typeof v.motivo === 'string';
  }
}

const esMarcada = (v: unknown): v is VentaMarcada =>
  esObjeto(v) &&
  esVentaDeLista(v.venta) &&
  Array.isArray(v.motivos) &&
  v.motivos.every(esMotivo) &&
  typeof v.nueva === 'boolean';

function leerMarcadas(cuerpo: unknown): VentasMarcadas | undefined {
  if (!esObjeto(cuerpo)) return undefined;
  const { ventas, nuevas, hasta, hay_mas } = cuerpo;
  const bien =
    Array.isArray(ventas) &&
    ventas.every(esMarcada) &&
    esEntero(nuevas) &&
    esEntero(hasta) &&
    typeof hay_mas === 'boolean';
  return bien ? (cuerpo as VentasMarcadas) : undefined;
}

const leerRevisadas = (cuerpo: unknown) =>
  esObjeto(cuerpo) && esEntero(cuerpo.nuevas) ? (cuerpo as Revisadas) : undefined;

const AL_ANULAR: unknown[] = ['vuelve', 'vuelve_y_se_conto', 'no_vuelve'];

function esLineaGuardada(v: unknown): boolean {
  if (!esObjeto(v) || !esEntero(v.importe)) return false;
  if (v.modo === 'otro') return true;
  const cuanto = v.modo === 'unidad' ? v.cantidad : v.gramos;
  return (
    (v.modo === 'unidad' || v.modo === 'peso' || v.modo === 'monto') &&
    typeof v.nombre === 'string' &&
    esEntero(cuanto) &&
    esEntero(v.precio) &&
    AL_ANULAR.includes(v.al_anular)
  );
}

/** De aquí sale cuánto dinero devolver y cómo: un medio que no se conoce no sirve. */
function esPago(v: unknown): v is Pago {
  if (!esObjeto(v)) return false;
  if (v.medio === 'efectivo') return esEntero(v.paga_con);
  if (v.medio === 'fiado') return typeof v.cliente_id === 'string';
  return v.medio === 'yape_plin' || v.medio === 'tarjeta';
}

/** La de esa venta, como `leerVenta`. */
function leerDetalle(id: string, cuerpo: unknown): VentaDetalle | undefined {
  if (!esObjeto(cuerpo) || cuerpo.id !== id) return undefined;
  const { hora, lineas, pago, monto_exacto, redondeo, total, anulada } = cuerpo;
  const bien =
    [hora, monto_exacto, redondeo, total].every(esEntero) &&
    Array.isArray(lineas) &&
    lineas.every(esLineaGuardada) &&
    esPago(pago) &&
    (anulada == null || esEntero(anulada));
  return bien ? (cuerpo as VentaDetalle) : undefined;
}

function leerAnulada(id: string, cuerpo: unknown): VentaAnulada | undefined {
  if (!esObjeto(cuerpo) || !Array.isArray(cuerpo.productos)) return undefined;
  const venta = leerDetalle(id, cuerpo.venta);
  // Si no dice cuándo se anuló, no lo está.
  if (!venta || !esEntero(venta.anulada)) return undefined;
  const { pago } = venta;
  // Sin su cliente, la deuda que se ve seguiría como si la venta valiera.
  if (pago.medio === 'fiado' && !leerCliente(pago.cliente_id, cuerpo.cliente)) return undefined;
  return cuerpo.productos.every(esProducto) ? (cuerpo as VentaAnulada) : undefined;
}

export const conSesion = (token: string) => ({ authorization: `Bearer ${token}` });

export function registrarBodega(
  url: string,
  bodegaId: string,
  registro: Registro,
): Promise<Resultado<SesionAbierta>> {
  return pedir(
    (signal) =>
      crearCliente(url).PUT('/v1/bodegas/{bodega_id}', {
        params: { path: { bodega_id: bodegaId } },
        body: registro,
        signal,
      }),
    [200, 201],
    leerSesion,
  );
}

export function ingresar(url: string, ingreso: Ingreso): Promise<Resultado<SesionAbierta>> {
  return pedir(
    (signal) => crearCliente(url).POST('/v1/sesiones', { body: ingreso, signal }),
    [201],
    leerSesion,
  );
}

/** Con `todas`, cierra también las demás de ese celular en esa bodega: cuando la persona toca «Salir». */
export function salir(url: string, token: string, todas?: boolean): Promise<Resultado<null>> {
  return pedir(
    (signal) =>
      crearCliente(url).DELETE('/v1/sesiones/actual', {
        headers: conSesion(token),
        params: { query: { todas: todas ? 'si' : undefined } },
        signal,
      }),
    [204],
    () => null,
  );
}

export function cambiarPin(
  url: string,
  token: string,
  cambio: CambioPin,
): Promise<Resultado<null>> {
  return pedir(
    (signal) =>
      crearCliente(url).PUT('/v1/pin', { headers: conSesion(token), body: cambio, signal }),
    [204],
    () => null,
  );
}

/** Una página de lo que cambió después de la versión `desde`; con 0, desde el principio. */
export function bajarProductos(
  url: string,
  token: string,
  desde?: number,
): Promise<Resultado<ListaProductos>> {
  return pedir(
    (signal) =>
      crearCliente(url).GET('/v1/productos', {
        headers: conSesion(token),
        params: { query: { desde } },
        signal,
      }),
    [200],
    leerLista,
  );
}

/** La primera página, sin catálogo guardado. */
export async function listarProductos(
  url: string,
  token: string,
): Promise<Resultado<Producto[]>> {
  const resultado = await bajarProductos(url, token);
  return resultado.estado === 'listo'
    ? { estado: 'listo', datos: resultado.datos.productos }
    : resultado;
}

/** Crea el producto con ese identificador o, con `edicion`, lo cambia. */
export function guardarProducto(
  url: string,
  token: string,
  id: string,
  datos: DatosProducto,
): Promise<Resultado<Producto>> {
  return pedir(
    (signal) =>
      crearCliente(url).PUT('/v1/productos/{producto_id}', {
        headers: conSesion(token),
        params: { path: { producto_id: id } },
        body: datos,
        signal,
      }),
    [200, 201],
    leerProducto,
  );
}

export function verProductoDueno(
  url: string,
  token: string,
  id: string,
): Promise<Resultado<ProductoDueno>> {
  return pedir(
    (signal) =>
      crearCliente(url).GET('/v1/dueno/productos/{producto_id}', {
        headers: conSesion(token),
        params: { path: { producto_id: id } },
        signal,
      }),
    [200],
    leerProductoDueno,
  );
}

/** Como `guardarProducto`, con el costo. */
export function guardarProductoDueno(
  url: string,
  token: string,
  id: string,
  datos: DatosProductoDueno,
): Promise<Resultado<ProductoDueno>> {
  return pedir(
    (signal) =>
      crearCliente(url).PUT('/v1/dueno/productos/{producto_id}', {
        headers: conSesion(token),
        params: { path: { producto_id: id } },
        body: datos,
        signal,
      }),
    [200, 201],
    leerProductoDueno,
  );
}

/**
 * `foto` nace en el celular: repetirla con el mismo identificador no cambia nada. `antes` es la que se
 * veía al elegirla; `null`, ninguna.
 */
export function ponerFoto(
  url: string,
  token: string,
  producto: string,
  foto: string,
  antes: string | null,
  jpeg: Uint8Array,
): Promise<Resultado<Producto>> {
  return pedir(
    (signal) =>
      crearCliente(url).PUT('/v1/productos/{producto_id}/foto/{foto_id}', {
        headers: { ...conSesion(token), 'content-type': 'image/jpeg' },
        params: {
          path: { producto_id: producto, foto_id: foto },
          query: { antes: antes ?? undefined },
        },
        // El contrato dice que los bytes de una imagen son un texto.
        body: jpeg as unknown as string,
        bodySerializer: (bytes) => bytes,
        signal,
      }),
    [200],
    leerProducto,
  );
}

/** `foto` es la que se ve: si el producto ya tiene otra, no se quita. */
export function quitarFoto(
  url: string,
  token: string,
  producto: string,
  foto: string,
): Promise<Resultado<Producto>> {
  return pedir(
    (signal) =>
      crearCliente(url).DELETE('/v1/productos/{producto_id}/foto/{foto_id}', {
        headers: conSesion(token),
        params: { path: { producto_id: producto, foto_id: foto } },
        signal,
      }),
    [200],
    leerProducto,
  );
}

/** Los bytes como llegaron: quien los guarda mira si son una foto. */
export function bajarFoto(
  url: string,
  token: string,
  foto: string,
): Promise<Resultado<Uint8Array>> {
  return pedir(
    (signal) =>
      crearCliente(url).GET('/v1/fotos/{foto_id}', {
        headers: conSesion(token),
        params: { path: { foto_id: foto } },
        parseAs: 'arrayBuffer',
        signal,
      }),
    [200],
    leerBytes,
  );
}

/** `id` es el de la llegada: repetirlo no suma otra vez. */
export function recibirMercaderia(
  url: string,
  token: string,
  id: string,
  datos: DatosLlegadaDueno,
): Promise<Resultado<ProductoDueno>> {
  return pedir(
    (signal) =>
      crearCliente(url).PUT('/v1/dueno/llegadas/{llegada_id}', {
        headers: conSesion(token),
        params: { path: { llegada_id: id } },
        body: datos,
        signal,
      }),
    [200, 201],
    leerProductoDueno,
    true,
  );
}

/** `id` es el de la corrección: repetirlo no la aplica otra vez. */
export function corregirStock(
  url: string,
  token: string,
  id: string,
  datos: DatosCorreccion,
): Promise<Resultado<Producto>> {
  return pedir(
    (signal) =>
      crearCliente(url).PUT('/v1/correcciones/{correccion_id}', {
        headers: conSesion(token),
        params: { path: { correccion_id: id } },
        body: datos,
        signal,
      }),
    [200, 201],
    leerProducto,
    true,
  );
}

/** Un rechazo que la app no conoce, si no es por la sesión ni por ir muy seguido, es de la venta. */
const comoInvalida = (status: number): CodigoError | undefined =>
  status >= 400 && status < 500 && status !== 401 && status !== 429
    ? 'venta_invalida'
    : undefined;

/** `id` es el de la venta: repetirla no la guarda otra vez. */
export function vender(
  url: string,
  token: string,
  id: string,
  datos: DatosVenta,
): Promise<Resultado<VentaGuardada> | Inesperada> {
  return pedirAlServidor(
    (signal) =>
      crearCliente(url).PUT('/v1/ventas/{venta_id}', {
        headers: conSesion(token),
        params: { path: { venta_id: id } },
        body: datos,
        signal,
      }),
    [200, 201],
    (cuerpo) => leerVenta(id, datos.pago, cuerpo),
    false,
    comoInvalida,
  );
}

/** Una página de las ventas de un día: sin `dia`, hoy; con `despuesDe`, las que siguen a esa. */
export function ventasDelDia(
  url: string,
  token: string,
  { dia, despuesDe }: { dia?: string; despuesDe?: string },
): Promise<Resultado<VentasDelDia>> {
  return pedir(
    (signal) =>
      crearCliente(url).GET('/v1/ventas', {
        headers: conSesion(token),
        params: { query: { dia, despues_de: despuesDe } },
        signal,
      }),
    [200],
    leerVentasDelDia,
  );
}

export function verVenta(
  url: string,
  token: string,
  id: string,
): Promise<Resultado<VentaDetalle>> {
  return pedir(
    (signal) =>
      crearCliente(url).GET('/v1/ventas/{venta_id}', {
        headers: conSesion(token),
        params: { path: { venta_id: id } },
        signal,
      }),
    [200],
    (cuerpo) => leerDetalle(id, cuerpo),
  );
}

/** Repetirla desde el mismo celular no la anula dos veces. `hora`: lo que marca el celular. */
export function anularVenta(
  url: string,
  token: string,
  id: string,
  hora: number,
): Promise<Resultado<VentaAnulada>> {
  return pedir(
    (signal) =>
      crearCliente(url).PUT('/v1/ventas/{venta_id}/anulacion', {
        headers: conSesion(token),
        params: { path: { venta_id: id } },
        body: { hora },
        signal,
      }),
    [200, 201],
    (cuerpo) => leerAnulada(id, cuerpo),
  );
}

/** Como `bajarProductos`, con los clientes. */
export function bajarClientes(
  url: string,
  token: string,
  desde?: number,
): Promise<Resultado<ListaClientes>> {
  return pedir(
    (signal) =>
      crearCliente(url).GET('/v1/clientes', {
        headers: conSesion(token),
        params: { query: { desde } },
        signal,
      }),
    [200],
    leerClientes,
  );
}

/** Crea el cliente con ese identificador: repetirlo no crea otro. */
export function guardarCliente(
  url: string,
  token: string,
  id: string,
  datos: DatosCliente,
): Promise<Resultado<Cliente>> {
  return pedir(
    (signal) =>
      crearCliente(url).PUT('/v1/clientes/{cliente_id}', {
        headers: conSesion(token),
        params: { path: { cliente_id: id } },
        body: datos,
        signal,
      }),
    [200, 201],
    (cuerpo) => leerCliente(id, cuerpo),
  );
}

/** Cambia el nombre y el celular de uno que ya existe. Solo el dueño. */
export function corregirCliente(
  url: string,
  token: string,
  id: string,
  datos: DatosClienteDueno,
): Promise<Resultado<Cliente>> {
  return pedir(
    (signal) =>
      crearCliente(url).PUT('/v1/dueno/clientes/{cliente_id}', {
        headers: conSesion(token),
        params: { path: { cliente_id: id } },
        body: datos,
        signal,
      }),
    [200],
    (cuerpo) => leerCliente(id, cuerpo),
  );
}

/** El cliente y una página de sus movimientos; con `despuesDe`, los que siguen a ese. */
export function verCuenta(
  url: string,
  token: string,
  id: string,
  despuesDe?: string,
): Promise<Resultado<CuentaCliente>> {
  return pedir(
    (signal) =>
      crearCliente(url).GET('/v1/clientes/{cliente_id}/cuenta', {
        headers: conSesion(token),
        params: { path: { cliente_id: id }, query: { despues_de: despuesDe } },
        signal,
      }),
    [200],
    (cuerpo) => leerCuenta(id, cuerpo),
  );
}

/** `pagoId` nace en el celular: repetirlo no lo resta otra vez. */
export function registrarPago(
  url: string,
  token: string,
  clienteId: string,
  pagoId: string,
  datos: DatosPago,
): Promise<Resultado<PagoGuardado>> {
  return pedir(
    (signal) =>
      crearCliente(url).PUT('/v1/clientes/{cliente_id}/pagos/{pago_id}', {
        headers: conSesion(token),
        params: { path: { cliente_id: clienteId, pago_id: pagoId } },
        body: datos,
        signal,
      }),
    [200, 201],
    (cuerpo) => leerRegistrado(clienteId, pagoId, cuerpo),
  );
}

/** Repetirla no lo anula dos veces. Solo el dueño. */
export function anularPago(
  url: string,
  token: string,
  pagoId: string,
): Promise<Resultado<PagoGuardado>> {
  return pedir(
    (signal) =>
      crearCliente(url).PUT('/v1/dueno/pagos/{pago_id}/anulacion', {
        headers: conSesion(token),
        params: { path: { pago_id: pagoId } },
        body: {},
        signal,
      }),
    [200, 201],
    (cuerpo) => leerPagoAnulado(pagoId, cuerpo),
  );
}

/** Los celulares que están abiertos. Solo el dueño. */
export function verCelulares(url: string, token: string): Promise<Resultado<CelularesAbiertos>> {
  return pedir(
    (signal) =>
      crearCliente(url).GET('/v1/dueno/celulares', { headers: conSesion(token), signal }),
    [200],
    leerCelulares,
  );
}

/** Cierra ese celular y entrega los que quedan; repetirlo no cambia nada. Solo el dueño. */
export function cerrarCelular(
  url: string,
  token: string,
  id: string,
): Promise<Resultado<CelularesAbiertos>> {
  return pedir(
    (signal) =>
      crearCliente(url).DELETE('/v1/dueno/celulares/{celular_id}', {
        headers: conSesion(token),
        params: { path: { celular_id: id } },
        signal,
      }),
    [200],
    leerCelulares,
  );
}

/** Una página de las ventas por revisar; con `despuesDe`, las que siguen a esa. Solo el dueño. */
export function ventasMarcadas(
  url: string,
  token: string,
  despuesDe?: string,
): Promise<Resultado<VentasMarcadas>> {
  return pedir(
    (signal) =>
      crearCliente(url).GET('/v1/dueno/ventas-marcadas', {
        headers: conSesion(token),
        params: { query: { despues_de: despuesDe } },
        signal,
      }),
    [200],
    leerMarcadas,
  );
}

/** Ya las vio hasta ahí; repetirlo no cambia nada. Solo el dueño. */
export function revisarMarcadas(
  url: string,
  token: string,
  hasta: number,
): Promise<Resultado<Revisadas>> {
  return pedir(
    (signal) =>
      crearCliente(url).PUT('/v1/dueno/ventas-marcadas/revision', {
        headers: conSesion(token),
        body: { hasta },
        signal,
      }),
    [200],
    leerRevisadas,
  );
}

const esMasVendido = (v: unknown): v is MasVendido =>
  esObjeto(v) &&
  typeof v.producto_id === 'string' &&
  typeof v.nombre === 'string' &&
  [v.unidades, v.gramos, v.importe].every(esEntero);

const esPeriodo = (v: unknown): v is Periodo =>
  esObjeto(v) &&
  typeof v.desde === 'string' &&
  [v.ventas, v.vendido, v.fiado, v.efectivo, v.de_pagos, v.devuelto].every(esEntero) &&
  Array.isArray(v.mas_vendidos) &&
  v.mas_vendidos.every(esMasVendido);

function leerResumen(cuerpo: unknown): Resumen | undefined {
  if (!esObjeto(cuerpo)) return undefined;
  const { hoy, de_hoy, de_7_dias, del_mes, dias } = cuerpo;
  const bien =
    typeof hoy === 'string' &&
    [de_hoy, de_7_dias, del_mes].every(esPeriodo) &&
    Array.isArray(dias) &&
    dias.length === 7 &&
    dias.every((d) => esObjeto(d) && typeof d.dia === 'string' && esEntero(d.vendido));
  return bien ? (cuerpo as Resumen) : undefined;
}

/** La ganancia puede no venir, o venir en `null`: no se sabe. */
const esGanancia = (v: unknown): v is Ganancia =>
  esObjeto(v) &&
  esEntero(v.sin_costo) &&
  esEntero(v.gastos) &&
  (v.ganancia == null || esEntero(v.ganancia));

function leerResumenDueno(cuerpo: unknown): ResumenDueno | undefined {
  if (!esObjeto(cuerpo)) return undefined;
  const { resumen, de_hoy, de_7_dias, del_mes } = cuerpo;
  const bien = leerResumen(resumen) && [de_hoy, de_7_dias, del_mes].every(esGanancia);
  return bien ? (cuerpo as ResumenDueno) : undefined;
}

/** Lo vendido hoy, en 7 días y en el mes, sin ganancia. */
export function verResumen(url: string, token: string): Promise<Resultado<Resumen>> {
  return pedir(
    (signal) =>
      crearCliente(url).GET('/v1/resumen', { headers: conSesion(token), signal }),
    [200],
    leerResumen,
  );
}

/** El mismo, con la ganancia de cada periodo. Solo el dueño. */
export function verResumenDueno(url: string, token: string): Promise<Resultado<ResumenDueno>> {
  return pedir(
    (signal) =>
      crearCliente(url).GET('/v1/dueno/resumen', { headers: conSesion(token), signal }),
    [200],
    leerResumenDueno,
  );
}

const esGasto = (v: unknown): v is Gasto =>
  esObjeto(v) &&
  typeof v.id === 'string' &&
  typeof v.concepto === 'string' &&
  esEntero(v.monto) &&
  typeof v.fecha === 'string';

/** El de ese `id`: uno de otro no dice nada de este. */
const leerGasto = (id: string, cuerpo: unknown) =>
  esGasto(cuerpo) && cuerpo.id === id ? cuerpo : undefined;

const esCompra = (v: unknown): v is Compra =>
  esObjeto(v) &&
  typeof v.id === 'string' &&
  typeof v.producto_id === 'string' &&
  typeof v.nombre === 'string' &&
  esForma(v.se_vende_por) &&
  esEntero(v.cantidad) &&
  (v.pagado == null || esEntero(v.pagado)) &&
  (v.proveedor == null || typeof v.proveedor === 'string') &&
  (v.anoto == null || typeof v.anoto === 'string') &&
  typeof v.dia === 'string';

/** Lo común de las dos listas de un mes. */
const esDeUnMes = (v: unknown): v is Record<string, unknown> =>
  esObjeto(v) &&
  typeof v.mes === 'string' &&
  typeof v.hoy === 'string' &&
  esDiaONada(v.anterior) &&
  esDiaONada(v.siguiente) &&
  typeof v.hay_mas === 'boolean';

function leerGastosDelMes(cuerpo: unknown): GastosDelMes | undefined {
  if (!esDeUnMes(cuerpo)) return undefined;
  const { suma, gastos } = cuerpo;
  const bien =
    esObjeto(suma) &&
    [suma.gastos, suma.gastado].every(esEntero) &&
    Array.isArray(gastos) &&
    gastos.every(esGasto);
  return bien ? (cuerpo as GastosDelMes) : undefined;
}

function leerComprasDelMes(cuerpo: unknown): ComprasDelMes | undefined {
  if (!esDeUnMes(cuerpo)) return undefined;
  const { suma, compras } = cuerpo;
  const bien =
    esObjeto(suma) &&
    [suma.compras, suma.pagado, suma.sin_monto].every(esEntero) &&
    Array.isArray(compras) &&
    compras.every(esCompra);
  return bien ? (cuerpo as ComprasDelMes) : undefined;
}

/** `id` nace en el celular: repetirlo no lo suma otra vez. Solo el dueño. */
export function anotarGasto(
  url: string,
  token: string,
  id: string,
  datos: DatosGasto,
): Promise<Resultado<Gasto>> {
  return pedir(
    (signal) =>
      crearCliente(url).PUT('/v1/dueno/gastos/{gasto_id}', {
        headers: conSesion(token),
        params: { path: { gasto_id: id } },
        body: datos,
        signal,
      }),
    [200, 201],
    (cuerpo) => leerGasto(id, cuerpo),
    true,
  );
}

/** Repetirlo no cambia nada. Solo el dueño. */
export function quitarGasto(url: string, token: string, id: string): Promise<Resultado<Gasto>> {
  return pedir(
    (signal) =>
      crearCliente(url).PUT('/v1/dueno/gastos/{gasto_id}/anulacion', {
        headers: conSesion(token),
        params: { path: { gasto_id: id } },
        body: {},
        signal,
      }),
    [200],
    (cuerpo) => leerGasto(id, cuerpo),
  );
}

/** Una página de los gastos de un mes: sin `mes`, el de hoy. Solo el dueño. */
export function verGastos(
  url: string,
  token: string,
  mes?: string,
  despuesDe?: string,
): Promise<Resultado<GastosDelMes>> {
  return pedir(
    (signal) =>
      crearCliente(url).GET('/v1/dueno/gastos', {
        headers: conSesion(token),
        params: { query: { mes, despues_de: despuesDe } },
        signal,
      }),
    [200],
    leerGastosDelMes,
  );
}

/** Como `verGastos`, con las compras. */
export function verCompras(
  url: string,
  token: string,
  mes?: string,
  despuesDe?: string,
): Promise<Resultado<ComprasDelMes>> {
  return pedir(
    (signal) =>
      crearCliente(url).GET('/v1/dueno/compras', {
        headers: conSesion(token),
        params: { query: { mes, despues_de: despuesDe } },
        signal,
      }),
    [200],
    leerComprasDelMes,
  );
}

/** Un PDF empieza en «%PDF»: lo que no, es una respuesta inesperada. */
function leerPdf(cuerpo: unknown): Uint8Array | undefined {
  if (!esObjeto(cuerpo)) return undefined;
  const bytes = new Uint8Array(cuerpo as unknown as ArrayBuffer);
  return [0x25, 0x50, 0x44, 0x46].every((byte, i) => bytes[i] === byte) ? bytes : undefined;
}

/** El PDF de las etiquetas. No guarda nada en el servidor. */
export function crearEtiquetas(
  url: string,
  token: string,
  pedido: PedidoEtiquetas,
): Promise<Resultado<Uint8Array>> {
  return pedir(
    (signal) =>
      crearCliente(url).POST('/v1/etiquetas', {
        headers: conSesion(token),
        body: pedido,
        parseAs: 'arrayBuffer',
        signal,
      }),
    [200],
    leerPdf,
  );
}

function leerNombre(cuerpo: unknown): NombreEncontrado | undefined {
  if (!esObjeto(cuerpo)) return undefined;
  const { nombre } = cuerpo;
  return nombre === null || typeof nombre === 'string' ? { nombre } : undefined;
}

/** El nombre de un código según Open Food Facts, o `null` si no se encontró. */
export function buscarNombre(
  url: string,
  token: string,
  codigo: string,
): Promise<Resultado<NombreEncontrado>> {
  return pedir(
    (signal) =>
      crearCliente(url).GET('/v1/nombres/{codigo}', {
        headers: conSesion(token),
        params: { path: { codigo } },
        signal,
      }),
    [200],
    leerNombre,
  );
}

/** Algo que no es un texto vale como no tenerlo. */
const leerAyuda = (cuerpo: unknown): Ayuda | undefined =>
  esObjeto(cuerpo)
    ? { whatsapp: typeof cuerpo.whatsapp === 'string' ? cuerpo.whatsapp : null }
    : undefined;

/** El contacto de quien alquila la app. Un servidor anterior no tiene la ruta: es no tener contacto. */
export function verAyuda(url: string): Promise<Resultado<Ayuda>> {
  return pedir(
    async (signal) => {
      const respuesta = await crearCliente(url).GET('/v1/ayuda', { signal });
      return respuesta.response.status === 404
        ? { data: { whatsapp: null }, response: respuesta.response }
        : respuesta;
    },
    [200, 404],
    leerAyuda,
  );
}

const leerPinCreado = (cuerpo: unknown): PinCreado | undefined =>
  leerSesion(cuerpo) && esEntero((cuerpo as PinCreado).restablecido)
    ? (cuerpo as PinCreado)
    : undefined;

/** Con el código que dio el administrador: cambia el PIN y abre la sesión. */
export function crearPinConCodigo(url: string, datos: PinConCodigo): Promise<Resultado<PinCreado>> {
  return pedir(
    (signal) => crearCliente(url).POST('/v1/pin/olvidado', { body: datos, signal }),
    [201],
    leerPinCreado,
  );
}

// El tipo obliga a que estén todos los del contrato, y ninguno más.
const PLANES: Record<MiSuscripcion['plan'], true> = { basico: true, negocio: true };
const ESTADOS_DEL_PLAN: Record<MiSuscripcion['estado'], true> = {
  prueba: true,
  activa: true,
  gracia: true,
  solo_ver: true,
};

const esUno = (posibles: object, v: unknown) => typeof v === 'string' && Object.hasOwn(posibles, v);

const esDia = (v: unknown) =>
  typeof v === 'string' && /^\d{4}-\d{2}-\d{2}$/.test(v) && !Number.isNaN(Date.parse(v));

function leerSuscripcion(cuerpo: unknown): MiSuscripcion | undefined {
  if (!esObjeto(cuerpo)) return undefined;
  const { plan, estado, ultimo_dia, vende_hasta, quedan, vende_hasta_hoy, celulares, cambio_hoy } =
    cuerpo;
  const bien =
    esUno(PLANES, plan) &&
    esUno(ESTADOS_DEL_PLAN, estado) &&
    [ultimo_dia, vende_hasta].every(esDia) &&
    (quedan == null || esEntero(quedan)) &&
    esEntero(celulares) &&
    typeof vende_hasta_hoy === 'boolean' &&
    typeof cambio_hoy === 'boolean';
  return bien ? (cuerpo as MiSuscripcion) : undefined;
}

/** El plan de la bodega y hasta cuándo vale. Solo el dueño. */
export function verSuscripcion(url: string, token: string): Promise<Resultado<MiSuscripcion>> {
  return pedir(
    (signal) =>
      crearCliente(url).GET('/v1/dueno/suscripcion', { headers: conSesion(token), signal }),
    [200],
    leerSuscripcion,
  );
}

const esVendedor = (v: unknown): v is Vendedor =>
  esObjeto(v) &&
  typeof v.id === 'string' &&
  typeof v.nombre === 'string' &&
  typeof v.celular === 'string' &&
  // Un estado nuevo no deja sin lista a una app anterior.
  typeof v.estado === 'string' &&
  (v.codigo_vence == null || esEntero(v.codigo_vence)) &&
  (v.usado == null || esEntero(v.usado));

function leerVendedores(cuerpo: unknown): ListaVendedores | undefined {
  if (!esObjeto(cuerpo) || !esEntero(cuerpo.tope)) return undefined;
  const { vendedores } = cuerpo;
  return Array.isArray(vendedores) && vendedores.every(esVendedor)
    ? (cuerpo as ListaVendedores)
    : undefined;
}

/** El de ese `id`: con el código de otro entraría otra persona. */
function leerConCodigo(id: string, cuerpo: unknown): VendedorConCodigo | undefined {
  if (!esObjeto(cuerpo)) return undefined;
  const { vendedor, codigo, vence } = cuerpo;
  const bien =
    esVendedor(vendedor) &&
    vendedor.id === id &&
    typeof codigo === 'string' &&
    /^[0-9]{12}$/.test(codigo) &&
    esEntero(vence);
  return bien ? (cuerpo as VendedorConCodigo) : undefined;
}

/** Los vendedores y cuántos permite el plan. Solo el dueño. */
export function verVendedores(url: string, token: string): Promise<Resultado<ListaVendedores>> {
  return pedir(
    (signal) =>
      crearCliente(url).GET('/v1/dueno/vendedores', { headers: conSesion(token), signal }),
    [200],
    leerVendedores,
  );
}

/** `id` nace en el celular: repetirlo no crea otro. Solo el dueño. */
export function agregarVendedor(
  url: string,
  token: string,
  id: string,
  datos: DatosVendedor,
): Promise<Resultado<VendedorConCodigo>> {
  return pedir(
    (signal) =>
      crearCliente(url).PUT('/v1/dueno/vendedores/{vendedor_id}', {
        headers: conSesion(token),
        params: { path: { vendedor_id: id } },
        body: datos,
        signal,
      }),
    [201],
    (cuerpo) => leerConCodigo(id, cuerpo),
  );
}

/** Un código para crear su PIN; también le devuelve el acceso. Solo el dueño. */
export function darCodigoAVendedor(
  url: string,
  token: string,
  id: string,
  datos: ConfirmaConPin,
): Promise<Resultado<VendedorConCodigo>> {
  return pedir(
    (signal) =>
      crearCliente(url).POST('/v1/dueno/vendedores/{vendedor_id}/codigos-de-pin', {
        headers: conSesion(token),
        params: { path: { vendedor_id: id } },
        body: datos,
        signal,
      }),
    [201],
    (cuerpo) => leerConCodigo(id, cuerpo),
  );
}

/** Le quita el acceso; repetirlo no cambia nada. Solo el dueño. */
export function quitarVendedor(
  url: string,
  token: string,
  id: string,
): Promise<Resultado<Vendedor>> {
  return pedir(
    (signal) =>
      crearCliente(url).DELETE('/v1/dueno/vendedores/{vendedor_id}', {
        headers: conSesion(token),
        params: { path: { vendedor_id: id } },
        signal,
      }),
    [200],
    (cuerpo) => (esVendedor(cuerpo) && cuerpo.id === id ? cuerpo : undefined),
  );
}

/** Escribe lo pagado en una compra que no lo dice. `repetido`: ya decía eso. Solo el dueño. */
export function completarCompra(
  url: string,
  token: string,
  id: string,
  datos: DatosDeCompra,
): Promise<Resultado<Compra>> {
  return pedir(
    (signal) =>
      crearCliente(url).PUT('/v1/dueno/compras/{compra_id}/pagado', {
        headers: conSesion(token),
        params: { path: { compra_id: id } },
        body: datos,
        signal,
      }),
    [200, 201],
    (cuerpo) => (esCompra(cuerpo) && cuerpo.id === id ? cuerpo : undefined),
    true,
  );
}

const leerCompraAnulada = (cuerpo: unknown) =>
  esObjeto(cuerpo) && esProducto(cuerpo.producto) && typeof cuerpo.resto === 'boolean'
    ? (cuerpo as CompraAnulada)
    : undefined;

/** Anula una compra; repetirlo no cambia nada. Solo el dueño. */
export function anularCompra(
  url: string,
  token: string,
  id: string,
): Promise<Resultado<CompraAnulada>> {
  return pedir(
    (signal) =>
      crearCliente(url).PUT('/v1/dueno/compras/{compra_id}/anulacion', {
        headers: conSesion(token),
        params: { path: { compra_id: id } },
        body: {},
        signal,
      }),
    [200, 201],
    leerCompraAnulada,
    true,
  );
}

/** Como `recibirMercaderia`, sin costo ni proveedor: la que usa un vendedor. */
export function anotarLlegada(
  url: string,
  token: string,
  id: string,
  datos: DatosLlegada,
): Promise<Resultado<Producto>> {
  return pedir(
    (signal) =>
      crearCliente(url).PUT('/v1/llegadas/{llegada_id}', {
        headers: conSesion(token),
        params: { path: { llegada_id: id } },
        body: datos,
        signal,
      }),
    [200, 201],
    leerProducto,
    true,
  );
}
