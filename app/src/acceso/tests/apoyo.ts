// Apoyo común de las pruebas de la app (specs 002 a 023). No es una prueba: Jest no la ejecuta.
// Simula lo que solo existe en un celular (almacén seguro, identificadores) y el servidor; lo
// que este sabe de stock y costo está en `stock.ts`; lo de ventas, en `ventas.ts`; lo de clientes,
// fiados y pagos, en `clientes.ts`; lo de celulares, en `celulares.ts`; lo de las ventas marcadas, en
// `marcadas.ts`; lo de gastos y compras, en `gastos.ts`; lo de fotos, en `fotos.ts`; lo de crear un PIN
// con un código, en `codigos.ts`; lo del plan y «Solo ver», en `plan.ts`; y lo de vendedores, en
// `vendedores.ts`.
// El catálogo guardado y el archivo `catalogo.db` se manejan desde `productos/tests/`; la venta
// a medias, la cola y `ventas.db`, desde `ventas/tests/`.
import type {
  CelularAbierto,
  Cliente,
  Compra,
  DatosCliente,
  DatosClienteDueno,
  DatosCorreccion,
  DatosDeCompra,
  DatosGasto,
  DatosLlegadaDueno,
  DatosPago,
  DatosProducto,
  DatosProductoDueno,
  DatosVenta,
  MedioDeCobro,
  MiSuscripcion,
  Producto,
  ProductoDueno,
  ResumenDueno,
  Rol,
  Vendedor,
  VentasDelDia,
} from '@mi-bodega/cliente';
import { act, fireEvent, renderRouter, screen, waitFor } from 'expo-router/testing-library';
import { Alert, AppState, type AppStateStatus, StyleSheet } from 'react-native';
import type { TestInstance } from 'test-renderer';

import contrato from '../../../../cliente/openapi.json';
import { conControl } from '../../productos/tests/datos';
import { camara, olvidarTomadas, permiso } from '../../tests/expo-camera';
import { vaciarSqlite } from '../../tests/expo-sqlite';
import { ESTE, libroDeCelulares, MENSAJE_CELULAR } from './celulares';
import { libroDeClientes, MENSAJE_CLIENTE } from './clientes';
import { libroDeCodigos, MENSAJE_PIN } from './codigos';
import { libroDeFotos, MENSAJE_FOTO, noEsUnaFoto } from './fotos';
import { type GastoDelServidor, libroDeGastos, MENSAJE_GASTO } from './gastos';
import { libroDeMarcadas, type MarcadaDelServidor } from './marcadas';
import { AL_DIA, ANOTAN, MENSAJE_PLAN } from './plan';
import { costoMostrado, libroDeStock, MENSAJE_STOCK, unoDe } from './stock';
import {
  calcular,
  diaEnLima,
  libroDeVentas,
  type LineaQueLlega,
  MENSAJE_VENTA,
} from './ventas';
import { libroDeVendedores, MENSAJE_VENDEDOR } from './vendedores';

// ---------------------------------------------------------------- expo-secure-store

export const almacen = new Map<string, string>();
/** Todo lo que se le pidió guardar al almacén, aunque después se haya borrado (CA-23). */
export const almacenado: string[] = [];
/** Milisegundos que tarda cada operación del almacén, como en un celular lento. */
export const demora = { ms: 0 };

/** Claves que este celular no puede leer, guardar o borrar: la operación del almacén falla. */
export const fallas = {
  leer: new Set<string>(),
  guardar: new Set<string>(),
  borrar: new Set<string>(),
};

const tardar = () =>
  demora.ms ? new Promise<void>((listo) => setTimeout(listo, demora.ms)) : Promise.resolve();

export const almacenSeguro = {
  isAvailableAsync: () => Promise.resolve(true),
  getItemAsync: async (clave: string) => {
    await tardar();
    if (fallas.leer.has(clave)) throw new Error('El almacén no responde');
    return almacen.get(clave) ?? null;
  },
  setItemAsync: async (clave: string, valor: string) => {
    await tardar();
    if (fallas.guardar.has(clave)) throw new Error('El almacén no responde');
    almacenado.push(`${clave}=${valor}`);
    almacen.set(clave, valor);
  },
  deleteItemAsync: async (clave: string) => {
    await tardar();
    if (fallas.borrar.has(clave)) throw new Error('El almacén no responde');
    almacen.delete(clave);
  },
  getItem: (clave: string) => almacen.get(clave) ?? null,
  setItem: (clave: string, valor: string) => {
    almacenado.push(`${clave}=${valor}`);
    almacen.set(clave, valor);
  },
};

// ---------------------------------------------------------------- expo-crypto

export const uuid = (n: number) => `00000000-0000-4000-8000-${String(n).padStart(12, '0')}`;
export const UUID = /^00000000-0000-4000-8000-\d{12}$/;
let creados = 0;
export const cripto = { randomUUID: () => uuid(++creados) };

// ---------------------------------------------------------------- datos inventados

export const TOKEN = '0f'.repeat(32);
export const OTRO_TOKEN = '9c'.repeat(32);
export const BODEGA = { id: uuid(900000), nombre: 'Bodega inventada' };
export const DISPOSITIVO = uuid(800000);
export const LECHE = {
  id: uuid(700000),
  codigo: conControl('775999000000'),
  nombre: 'Leche inventada',
  se_vende_por: 'unidad' as const,
  precio: 450,
  stock: 0,
  contado: false,
  version: 1,
  edicion: 1,
};

export const MENSAJE = {
  credenciales: 'El celular o el PIN no son correctos.',
  sesionCerrada: 'Vuelve a entrar con tu celular y tu PIN.',
  celularRegistrado: 'Ese celular ya tiene una cuenta. Toca «Ya tengo cuenta».',
  pinFacil: 'Ese PIN es fácil de adivinar. Elige otro.',
  celularInvalido: 'Escribe un celular de 9 números que empiece en 9.',
  noDisponible: 'El servidor no responde. Prueba de nuevo en un minuto.',
  pinDistintos: 'Los dos PIN no son iguales.',
  sinConexion: 'No hay conexión con el servidor. Revisa tu internet y prueba de nuevo.',
  // 003 · valores.md, «Errores nuevos».
  pinActualErrado: 'Ese no es tu PIN de ahora. Prueba otra vez.',
  pinIgual: 'El PIN nuevo es igual al de ahora. Elige otro.',
  demasiados: 'El PIN se escribió mal varias veces. Por seguridad, hay que esperar.',
  demasiadosIngresos: 'Entraste muchas veces hoy.',
  conexionFrenada:
    'Hay muchos errores desde tu internet. Cambia de wifi a datos, o de datos a wifi, y prueba de nuevo.',
  registrosFrenados:
    'Hoy se crearon muchas bodegas desde tu internet. Cambia de wifi a datos, o de datos a wifi, y prueba de nuevo.',
  // 003 · plan.md, «Pantallas».
  pinNuevosDistintos: 'Los dos PIN nuevos no son iguales.',
  cambioSinConexion:
    'No hay conexión con el servidor. Si al probar de nuevo dice que ese no es tu PIN de ahora, tu PIN ya cambió: usa el nuevo.',
  pinCambiado: 'Listo. Tu PIN cambió.',
  // 003 · valores.md, «Casos raros en la app».
  noPudoCerrar: 'Tu celular no pudo cerrar la sesión. Prueba de nuevo.',
  // 004 · valores.md, «Errores nuevos».
  codigoInvalido:
    'Ese código está incompleto o tiene un número mal. Revísalo, o déjalo vacío y la app crea uno.',
  codigoDeOtraTienda:
    'Ese código lo puso otra tienda y puede repetirse. Déjalo vacío y la app crea uno.',
  nombreDeProductoInvalido:
    'Escribe el nombre del producto con letras o números, 60 como máximo.',
  precioInvalido: 'El precio va de S/ 0.01 a S/ 99999.99.',
  productoNoExiste: 'Ese producto ya no está en tu bodega.',
  codigoRepetido: 'Otro de tus productos ya tiene ese código.',
  productoCambiado:
    'Este producto cambió mientras lo escribías. Si guardas otra vez, queda lo que escribiste.',
  // 005 · valores.md, «Errores nuevos».
  ...MENSAJE_STOCK,
  // 006 y 009 · valores.md, «Errores nuevos».
  ...MENSAJE_VENTA,
  // 010 y 011 · valores.md, «Errores nuevos».
  ...MENSAJE_CLIENTE,
  // 013 · valores.md, «Errores nuevos» y «Por qué se cerró».
  ...MENSAJE_CELULAR,
  // 016 · valores.md, «Errores nuevos».
  ...MENSAJE_GASTO,
  // 019 · valores.md, «Errores nuevos».
  ...MENSAJE_FOTO,
  // 021 · valores.md, «Errores nuevos».
  ...MENSAJE_PIN,
  // 022 · valores.md, «Errores».
  ...MENSAJE_PLAN,
  // 023 · valores.md, «Errores nuevos».
  ...MENSAJE_VENDEDOR,
  // 014 · valores.md, «Errores».
  fueraDePlazo:
    'Esta venta se hizo más de 3 días después de cerrarse la sesión de este celular.',
};

/** Sin `rol`, como la dejaba la app hasta la 022. */
export function guardarSesion(rol?: Rol) {
  almacen.set('dispositivo', DISPOSITIVO);
  almacen.set('sesion', JSON.stringify({ token: TOKEN, bodega: BODEGA, rol }));
}

export const sesionGuardada = (): unknown => {
  const texto = almacen.get('sesion');
  return texto === undefined ? undefined : (JSON.parse(texto) as unknown);
};

/**
 * `pases` del celular: `[[número, token, bodega], …]`, del más reciente al más antiguo. Hasta la 013 no
 * llevaban la bodega (014, valores.md, «En el celular»).
 */
export const pasesGuardados = (): unknown => {
  const texto = almacen.get('pases');
  return texto === undefined ? undefined : (JSON.parse(texto) as unknown);
};

/** Un token inventado distinto para cada `n` de 0 a 255. */
export const token = (n: number) => n.toString(16).padStart(2, '0').repeat(32);

// ---------------------------------------------------------------- servidor simulado

export type Operacion =
  | 'registrar_bodega'
  | 'ingresar'
  | 'salir'
  | 'cambiar_pin'
  | 'listar_productos'
  | 'guardar_producto';

/** Las cinco rutas de la 005. */
export type OperacionDeStock =
  | 'ver_producto_dueno'
  | 'guardar_producto_dueno'
  | 'recibir_mercaderia_dueno'
  | 'recibir_mercaderia'
  | 'corregir_stock';

/** Las cuatro de la 006 y la 009. */
export type OperacionDeVentas = 'vender' | 'listar_ventas' | 'ver_venta' | 'anular_venta';

/** Las cuatro de la 010. */
export type OperacionDeClientes =
  | 'listar_clientes'
  | 'crear_cliente'
  | 'corregir_cliente'
  | 'ver_cuenta';

/** Las dos de la 011. */
export type OperacionDePagos = 'registrar_pago' | 'anular_pago';

/** Las dos de la 013. */
export type OperacionDeCelulares = 'ver_celulares' | 'cerrar_celular';

/** Las dos de la 014. */
export type OperacionDeMarcadas = 'ver_ventas_marcadas' | 'revisar_ventas_marcadas';

/** Las dos de la 015. */
export type OperacionDeResumen = 'ver_resumen' | 'ver_resumen_dueno';

/** Las cuatro de la 016. */
export type OperacionDeGastos = 'anotar_gasto' | 'quitar_gasto' | 'ver_gastos' | 'ver_compras';

/** La de la 018 que la app pide sola. */
export type OperacionDeNombres = 'buscar_nombre';

/** La de las etiquetas (018). */
export type OperacionDeEtiquetas = 'crear_etiquetas';

/** Las tres de la 019. */
export type OperacionDeFotos = 'poner_foto' | 'quitar_foto' | 'ver_foto';

/** Las dos de la 021 que pide la app. */
export type OperacionDePin = 'ayuda' | 'crear_pin_con_codigo';

/** La de la 022. */
export type OperacionDePlan = 'ver_suscripcion';

/** Las cuatro de vendedores de la 023. */
export type OperacionDeVendedores =
  | 'ver_vendedores'
  | 'agregar_vendedor'
  | 'dar_codigo_a_vendedor'
  | 'quitar_vendedor';

/** Las dos de compras de la 023. */
export type OperacionDeCompras = 'completar_compra' | 'anular_compra';

/** Lo que contesta el servidor simulado en vez de un PDF de verdad: solo importa cómo empieza. */
export const PDF = '%PDF-1.7 inventado';

export type CualOperacion =
  | Operacion
  | OperacionDeStock
  | OperacionDeVentas
  | OperacionDeClientes
  | OperacionDePagos
  | OperacionDeCelulares
  | OperacionDeMarcadas
  | OperacionDeResumen
  | OperacionDeGastos
  | OperacionDeNombres
  | OperacionDeEtiquetas
  | OperacionDeFotos
  | OperacionDePin
  | OperacionDePlan
  | OperacionDeVendedores
  | OperacionDeCompras;

export type Pedido = {
  operacion: CualOperacion;
  metodo: string;
  url: string;
  /** Sin la consulta: lo que va tras «?» queda en `url`. */
  ruta: string;
  autorizacion: string | null;
  tipo: string | null;
  cuerpo: Record<string, string> | null;
  /** El cuerpo tal como salió, para compararlo letra por letra (008, CA-24). */
  texto: string;
  /** Lo que salió en `poner_foto`, que no es JSON (019). */
  bytes: Uint8Array | null;
};

/**
 * `sin_conexion`: la red falla y el servidor no se entera. `se_pierde`: el servidor hace lo suyo,
 * pero su respuesta no llega. `colgado`: el servidor no contesta nunca.
 */
export type Respuesta =
  | { status: number; cuerpo?: unknown; texto?: string; bytes?: Uint8Array }
  | 'sin_conexion'
  | 'se_pierde'
  | 'colgado';

/** `normal`: contesta lo que le toca. Sirve para soltar un pedido retenido. */
export type Puesta = Respuesta | 'normal';

const MENSAJE_DE_CHOQUE = {
  codigo_repetido: MENSAJE.codigoRepetido,
  producto_cambiado: MENSAJE.productoCambiado,
  stock_cambiado: MENSAJE.stockCambiado,
  forma_cambiada: MENSAJE.formaCambiada,
  ya_guardado: MENSAJE.yaGuardado,
};

/** Los 409, con el producto que choca. */
export const choque = (
  codigo: keyof typeof MENSAJE_DE_CHOQUE,
  producto: unknown,
): Respuesta => ({
  status: 409,
  cuerpo: { codigo, mensaje: MENSAJE_DE_CHOQUE[codigo], producto },
});

export const error = (
  status: number,
  codigo: string,
  mensaje: string,
  esperaSegundos?: number,
): Respuesta => ({
  status,
  cuerpo: {
    codigo,
    mensaje,
    ...(esperaSegundos === undefined ? {} : { espera_segundos: esperaSegundos }),
  },
});

type Ruta = {
  operationId: string;
  security?: unknown[];
  requestBody?: { content: Record<string, { schema: { $ref: string } }> };
};
const rutas = contrato.paths as unknown as Record<string, Record<string, Ruta>>;
const esquemas = contrato.components.schemas as unknown as Record<
  string,
  Esquema
>;
type Esquema = {
  required?: string[];
  properties?: Record<string, { enum?: string[] }>;
  oneOf?: Esquema[];
};

function buscarRuta(metodo: string, ruta: string): Ruta | undefined {
  for (const [plantilla, metodos] of Object.entries(rutas)) {
    const patron = new RegExp(`^${plantilla.replace(/\{[^}]+\}/g, '[^/?]+')}$`);
    const operacion = metodos[metodo.toLowerCase()];
    if (operacion && patron.test(ruta)) return operacion;
  }
  return undefined;
}

const esUuid = (v: unknown) =>
  typeof v === 'string' && /^[0-9a-f]{8}-([0-9a-f]{4}-){3}[0-9a-f]{12}$/i.test(v);

/** Entero de `desde` a `hasta`. */
const entre = (v: unknown, desde: number, hasta: number) =>
  Number.isSafeInteger(v) && Number(v) >= desde && Number(v) <= hasta;

const opcionalEntre = (v: unknown, desde: number, hasta: number) =>
  v == null || entre(v, desde, hasta);

const MONTO_MAXIMO = 9_999_999;
/** Lo más que cobra una venta y lo más con que se paga (006). */
const TOTAL_MAXIMO = 99_999_999;
/** `hora` y `reloj`: hasta el final del año 9999. */
const HORA_MAXIMA = 253_402_300_799_999;
/** valores.md, «Topes»: lo que llega de una vez y lo que hay al contar o al crear. */
const tope = (forma: unknown, llega: boolean) =>
  forma === 'kilo' ? (llega ? 999_999 : 9_999_999) : llega ? 9_999 : 99_999;

/** `costo_visto`: el par `Costo` que se mostraba, y solo junto a un `costo` (005). */
function revisarCostoVisto(nombre: string, costo: unknown, visto: unknown): string[] {
  if (visto == null) return [];
  if (costo == null) return [`${nombre}: costo_visto sin costo`];
  const par = visto as Record<string, unknown>;
  return [
    ...revisarCampos(`${nombre}: costo_visto`, 'Costo', par),
    ...(entre(par.pagado, 1, MONTO_MAXIMO) && entre(par.cantidad, 1, 9_999_999)
      ? []
      : [`${nombre}: costo_visto fuera de su tope`]),
  ];
}

/**
 * Que estén los obligatorios del contrato y que no sobre ninguno. En una unión (`LineaDeVenta`,
 * `Pago`), los de la variante que diga `cual`.
 */
function revisarCampos(
  nombre: string,
  esquema: string,
  objeto: unknown,
  cual?: string,
): string[] {
  const declarado = esquemas[esquema];
  const variante = cual && String((objeto as Record<string, unknown>)[cual]);
  const suyo = variante
    ? declarado?.oneOf?.find((o) => o.properties?.[cual]?.enum?.includes(variante))
    : declarado;
  if (!suyo) return [`${nombre}: «${cual}» no está en ${esquema}`];
  const enviados = Object.keys(objeto ?? {}).sort();
  const obligatorios = [...(suyo.required ?? [])].sort();
  const permitidos = Object.keys(suyo.properties ?? {});
  return obligatorios.some((c) => !enviados.includes(c)) ||
    enviados.some((c) => !permitidos.includes(c))
    ? [`${nombre}: campos «${enviados.join()}», se esperaba «${obligatorios.join()}»`]
    : [];
}

/** 017, «Topes»: de 2020-01-01 a 2099-12-31, y un día que exista. */
function revisarVence(nombre: string, d: Record<string, unknown>): string[] {
  if (!('vence' in d)) return [];
  const v = String(d.vence);
  const bien =
    /^20[2-9][0-9]-[0-9]{2}-[0-9]{2}$/.test(v) &&
    !Number.isNaN(Date.parse(v)) &&
    new Date(Date.parse(v)).toISOString().startsWith(v);
  return bien ? [] : [`${nombre}: vence`];
}

/** Los tipos y límites de `DatosProducto`. */
function revisarProducto(nombre: string, objeto: unknown): string[] {
  const fallas: string[] = [];
  const d = (objeto ?? {}) as Record<string, unknown>;
  if (typeof d.nombre !== 'string') fallas.push(`${nombre}: nombre no es texto`);
  if (d.se_vende_por !== 'unidad' && d.se_vende_por !== 'kilo') {
    fallas.push(`${nombre}: se_vende_por`);
  }
  if (!entre(d.precio, 1, MONTO_MAXIMO)) {
    fallas.push(`${nombre}: precio no son céntimos de 1 a 9999999`);
  }
  if (d.edicion != null && !Number.isInteger(d.edicion)) fallas.push(`${nombre}: edicion`);
  if (d.codigo != null && typeof d.codigo !== 'string') fallas.push(`${nombre}: codigo`);
  if (!opcionalEntre(d.stock, 0, tope(d.se_vende_por, false))) {
    fallas.push(`${nombre}: stock fuera de su tope`);
  }
  if (d.stock != null && d.edicion != null) fallas.push(`${nombre}: stock con edicion`);
  // 017: vacíos no viajan; con algo, dentro de sus topes.
  const maximo = d.se_vende_por === 'kilo' ? 9_999_999 : 99_999;
  if ('minimo' in d && !entre(d.minimo, 1, maximo)) fallas.push(`${nombre}: minimo`);
  fallas.push(...revisarVence(nombre, d));
  return fallas;
}

/** Los tipos y límites de `DatosLlegada`. */
function revisarLlegada(nombre: string, objeto: unknown): string[] {
  const fallas: string[] = [];
  const d = (objeto ?? {}) as Record<string, unknown>;
  if (!esUuid(d.producto_id)) fallas.push(`${nombre}: producto_id no es un UUID`);
  if (d.se_vende_por !== 'unidad' && d.se_vende_por !== 'kilo') {
    fallas.push(`${nombre}: se_vende_por`);
  }
  fallas.push(...revisarVence(nombre, d));
  if (!entre(d.cantidad, 1, tope(d.se_vende_por, true))) {
    fallas.push(`${nombre}: cantidad fuera de su tope`);
  }
  if (!opcionalEntre(d.precio, 1, MONTO_MAXIMO)) fallas.push(`${nombre}: precio`);
  return fallas;
}

/** Hasta dónde va lo que trae una línea de una venta (006 y 008, «Topes»). */
const TOPES_DE_LINEA: Record<string, [campo: string, hasta: number][]> = {
  unidad: [['cantidad', 9_999], ['precio', MONTO_MAXIMO]],
  peso: [['gramos', 999_999], ['precio', MONTO_MAXIMO]],
  monto: [['monto', MONTO_MAXIMO], ['precio', MONTO_MAXIMO]],
  otro: [['monto', MONTO_MAXIMO]],
};

/** `DatosVenta` por dentro (006 y 008): sus líneas, su pago y sus topes. */
function revisarVenta(nombre: string, d: Record<string, unknown>): string[] {
  const lineas = Array.isArray(d.lineas) ? (d.lineas as Record<string, unknown>[]) : [];
  const pago = (d.pago ?? {}) as Record<string, unknown>;
  return [
    ...(entre(lineas.length, 1, 200) ? [] : [`${nombre}: ${lineas.length} líneas`]),
    ...lineas.flatMap((l, i) => [
      ...revisarCampos(`${nombre}: línea ${i + 1}`, 'LineaDeVenta', l, 'modo'),
      ...(l.modo === 'otro' || esUuid(l.producto_id)
        ? []
        : [`${nombre}: línea ${i + 1}: producto_id`]),
      ...(TOPES_DE_LINEA[String(l.modo)] ?? []).flatMap(([campo, hasta]) =>
        entre(l[campo], 1, hasta) ? [] : [`${nombre}: línea ${i + 1}: ${campo}`],
      ),
    ]),
    ...revisarCampos(`${nombre}: pago`, 'Pago', pago, 'medio'),
    ...(pago.medio !== 'efectivo' || entre(pago.paga_con, 1, TOTAL_MAXIMO)
      ? []
      : [`${nombre}: paga_con`]),
    ...(entre(d.total, 1, TOTAL_MAXIMO) ? [] : [`${nombre}: total`]),
    ...(entre(d.hora, 0, HORA_MAXIMA) ? [] : [`${nombre}: hora`]),
    ...(entre(d.reloj, 0, HORA_MAXIMA) ? [] : [`${nombre}: reloj`]),
  ];
}

/** `DatosCliente`: textos. Lo que está mal escrito lo dice el 422; un 400 no debe pasar. */
const revisarCliente = (nombre: string, d: Record<string, unknown>): string[] => [
  ...(typeof d.nombre === 'string' ? [] : [`${nombre}: nombre no es texto`]),
  ...(d.celular == null || typeof d.celular === 'string' ? [] : [`${nombre}: celular`]),
];

const MOTIVOS = ['conteo', 'se_malogro', 'se_perdio', 'uso_propio', 'mal_anotado'];

/** Lo que cada cuerpo pide además de sus campos: tipos, límites y lo que lleva dentro. */
const REVISORES: Record<string, (nombre: string, d: Record<string, unknown>) => string[]> = {
  DatosProducto: revisarProducto,
  DatosProductoDueno: (nombre, d) => [
    ...revisarCampos(nombre, 'DatosProducto', d.datos),
    ...revisarProducto(nombre, d.datos),
    ...(opcionalEntre(d.costo, 1, MONTO_MAXIMO) ? [] : [`${nombre}: costo`]),
    ...revisarCostoVisto(nombre, d.costo, d.costo_visto),
  ],
  DatosLlegada: revisarLlegada,
  DatosLlegadaDueno: (nombre, d) => [
    ...revisarCampos(nombre, 'DatosLlegada', d.llegada),
    ...revisarLlegada(nombre, d.llegada),
    ...(opcionalEntre(d.pagado, 1, MONTO_MAXIMO) ? [] : [`${nombre}: pagado`]),
    ...(d.proveedor == null || typeof d.proveedor === 'string' ? [] : [`${nombre}: proveedor`]),
  ],
  DatosCorreccion: (nombre, d) => [
    ...(esUuid(d.producto_id) ? [] : [`${nombre}: producto_id no es un UUID`]),
    ...(d.se_vende_por === 'unidad' || d.se_vende_por === 'kilo'
      ? []
      : [`${nombre}: se_vende_por`]),
    ...(Number.isSafeInteger(d.habia) ? [] : [`${nombre}: habia`]),
    ...(entre(d.hay, 0, tope(d.se_vende_por, false)) ? [] : [`${nombre}: hay fuera de su tope`]),
    ...(d.motivo == null || MOTIVOS.includes(d.motivo as string) ? [] : [`${nombre}: motivo`]),
  ],
  DatosVenta: revisarVenta,
  DatosCliente: revisarCliente,
  DatosClienteDueno: (nombre, d) => [
    ...revisarCliente(nombre, d),
    ...(entre(d.edicion, 1, 2_147_483_647) ? [] : [`${nombre}: edicion`]),
  ],
  // Un monto que no sirve lo dice el 422, como en `DatosCliente`.
  DatosPago: (nombre, d) => [
    ...(Number.isSafeInteger(d.monto) ? [] : [`${nombre}: monto no son céntimos enteros`]),
    ...(['efectivo', 'yape_plin', 'tarjeta'].includes(d.medio as string)
      ? []
      : [`${nombre}: medio`]),
  ],
  // 018, «Topes de etiquetas»: de 1 a 200 sumando, cada una 1 o más y cada producto una vez.
  PedidoEtiquetas: (nombre, d) => {
    const pedidas = Array.isArray(d.etiquetas) ? (d.etiquetas as Record<string, unknown>[]) : [];
    const total = pedidas.reduce((suma, e) => suma + Number(e.cuantas), 0);
    return [
      ...(['a4', 'carta', 'etiquetera'].includes(d.tamano as string) ? [] : [`${nombre}: tamano`]),
      ...(entre(total, 1, 200) ? [] : [`${nombre}: ${total} etiquetas`]),
      ...(new Set(pedidas.map((e) => e.producto_id)).size === pedidas.length
        ? []
        : [`${nombre}: un producto va dos veces`]),
      ...pedidas.flatMap((e) =>
        Object.keys(e).sort().join() === 'cuantas,producto_id' &&
        esUuid(e.producto_id) &&
        entre(e.cuantas, 1, 200)
          ? []
          : [`${nombre}: ${JSON.stringify(e)}`],
      ),
    ];
  },
  DatosAnulacion: (nombre, d) => (entre(d.hora, 0, HORA_MAXIMA) ? [] : [`${nombre}: hora`]),
  // Los tipos y topes de la 016: lo que no los cumpla la app no debe enviarlo.
  DatosGasto: (nombre, d) => [
    ...(typeof d.concepto === 'string' && d.concepto.trim() ? [] : [`${nombre}: concepto`]),
    ...(entre(d.monto, 1, MONTO_MAXIMO) ? [] : [`${nombre}: monto`]),
    ...(/^\d{4}-\d{2}-\d{2}$/.test(String(d.fecha)) ? [] : [`${nombre}: fecha`]),
  ],
  // 021: la app manda el código limpio. Los 422 del celular y del PIN los dice el servidor.
  PinConCodigo: (nombre, d) => [
    ...(/^[0-9]{12}$/.test(String(d.codigo)) ? [] : [`${nombre}: codigo no son 12 cifras`]),
    ...(/^[0-9]{6}$/.test(String(d.nuevo)) ? [] : [`${nombre}: nuevo no son 6 cifras`]),
    ...(esUuid(d.dispositivo) ? [] : [`${nombre}: dispositivo no es un UUID`]),
  ],
  Ingreso: (nombre, d) =>
    d.cerrar_los_demas == null || typeof d.cerrar_los_demas === 'boolean'
      ? []
      : [`${nombre}: cerrar_los_demas no es sí o no`],
  // 023: los 422 del nombre y del celular los dice el servidor; el PIN va entero.
  DatosVendedor: (nombre, d) => [
    ...(typeof d.nombre === 'string' && typeof d.celular === 'string'
      ? []
      : [`${nombre}: nombre o celular no es texto`]),
    ...(/^[0-9]{6}$/.test(String(d.pin)) ? [] : [`${nombre}: pin no son 6 cifras`]),
  ],
  ConfirmaConPin: (nombre, d) =>
    /^[0-9]{6}$/.test(String(d.pin)) ? [] : [`${nombre}: pin no son 6 cifras`],
  DatosRevision: (nombre, d) =>
    entre(d.hasta, 0, Number.MAX_SAFE_INTEGER) ? [] : [`${nombre}: hasta`],
};

/** Lo que admite la consulta de cada operación. */
const CONSULTAS: Partial<Record<CualOperacion, Record<string, (valor: string) => boolean>>> = {
  salir: { todas: (valor) => valor === 'si' },
  listar_productos: { desde: (valor) => /^\d+$/.test(valor) },
  listar_clientes: { desde: (valor) => /^\d+$/.test(valor) },
  ver_cuenta: { despues_de: esUuid },
  ver_ventas_marcadas: { despues_de: esUuid },
  ver_gastos: { mes: (valor) => /^\d{4}-\d{2}$/.test(valor), despues_de: esUuid },
  ver_compras: { mes: (valor) => /^\d{4}-\d{2}$/.test(valor), despues_de: esUuid },
  poner_foto: { antes: esUuid },
  listar_ventas: { dia: (valor) => /^\d{4}-\d{2}-\d{2}$/.test(valor), despues_de: esUuid },
};

/** La consulta solo lleva lo de su operación. */
function revisarConsulta(pedido: Pedido): string[] {
  const nombres = [...new URL(pedido.url).searchParams];
  const admite = CONSULTAS[pedido.operacion] ?? {};
  const bien = nombres.every(
    ([clave, valor]) => Object.hasOwn(admite, clave) && admite[clave]!(valor),
  );
  return bien ? [] : [`${pedido.metodo} ${pedido.url}: consulta que no está en el contrato`];
}

/** Lo que el pedido incumple de `cliente/openapi.json`. */
function revisar(pedido: Pedido, ruta: Ruta): string[] {
  const fallas: string[] = [];
  const nombre = `${pedido.metodo} ${pedido.ruta}`;
  const conSesion = Boolean(ruta.security?.length);
  // En estas rutas el tramo que sigue es un identificador.
  const conId = /\/(?:productos|llegadas|correcciones|ventas|clientes|pagos|celulares|gastos|compras|vendedores|fotos?)\/([^/]*)/g;
  if ([...pedido.ruta.matchAll(conId)].some(([, id]) => !esUuid(id))) {
    fallas.push(`${nombre}: el identificador no es un UUID`);
  }
  if (conSesion && !/^Bearer [0-9a-f]{64}$/.test(pedido.autorizacion ?? '')) {
    fallas.push(`${nombre}: falta Authorization: Bearer`);
  }
  if (!conSesion && pedido.autorizacion !== null) fallas.push(`${nombre}: sobra Authorization`);
  if (pedido.operacion === 'poner_foto') {
    // Lo que no cumpla «Qué se acepta» la app no debe enviarlo.
    const falla = noEsUnaFoto(pedido.bytes!);
    return falla ? [...fallas, `${nombre}: ${falla}`] : fallas;
  }
  const esquema = ruta.requestBody?.content['application/json']?.schema.$ref.split('/').pop();
  if (!esquema) {
    if (pedido.cuerpo !== null) fallas.push(`${nombre}: no lleva cuerpo`);
    return fallas;
  }
  if (!pedido.tipo?.startsWith('application/json')) fallas.push(`${nombre}: falta content-type`);
  const revisor = REVISORES[esquema];
  if (revisor) fallas.push(...revisor(nombre, pedido.cuerpo ?? {}));
  fallas.push(...revisarCampos(nombre, esquema, pedido.cuerpo));
  // `pase`, si va, es un token o `null`.
  const pase: unknown = pedido.cuerpo?.pase;
  if (pase !== undefined && pase !== null && !(typeof pase === 'string' && /^[0-9a-f]{64}$/.test(pase))) {
    fallas.push(`${nombre}: pase no es un token`);
  }
  // Los dos de la 013: `modelo` y, al ingresar, `cerrar`. Vacíos, no van.
  const { modelo, cerrar } = (pedido.cuerpo ?? {}) as Record<string, unknown>;
  if (modelo != null && !(typeof modelo === 'string' && modelo.trim())) {
    fallas.push(`${nombre}: modelo vacío`);
  }
  if (cerrar != null && !esUuid(cerrar)) fallas.push(`${nombre}: cerrar no es un UUID`);
  return fallas;
}

export function instalarServidor() {
  const colas = new Map<CualOperacion, (Puesta | Promise<Puesta>)[]>();

  const servidor = {
    pedidos: [] as Pedido[],
    violaciones: [] as string[],
    /** Lo que tiene la bodega: cada producto con su `version`. */
    productos: [LECHE] as unknown[],
    /** Los clientes de la bodega, cada uno con su `version` (010). Se pone la lista y ya. */
    clientes: [] as Cliente[],
    /** Cuántos da cada página de clientes y de una cuenta, como el servidor de verdad. */
    clientesPorPagina: 200,
    movimientosPorPagina: 50,
    /** Los celulares abiertos de la bodega (013). El que tiene `este` es el de la app. */
    celulares: [ESTE] as CelularAbierto[],
    /** Cuántos permite el plan: 5 o, en Básico, 1. */
    tope: 5,
    /** Quien ingresa no es el dueño: con el tope lleno no ve la lista. */
    entraUnVendedor: false,
    /**
     * Otro celular cierra este: desde ahora, a ese token se le contesta 401 `sesion_cerrada` con ese
     * mensaje. Sin decirlo, es el de la última sesión que se abrió. Vender es la única ruta que lo sigue
     * aceptando, y entra sin contar nada: `productos` vacío y sin `cliente` (014). Para que tampoco
     * entregue, `olvidarToken`.
     */
    cerrarEste(mensaje: string, suToken = ultimoToken) {
      cerrados.set(suToken, mensaje);
      servidor.celulares = servidor.celulares.filter((c) => !c.este);
    },
    /** Cambiaron el PIN, o pasó 90 días sin usarse: con ese token cerrado ya no se entrega nada (014). */
    olvidarToken(suToken = ultimoToken) {
      if (!cerrados.has(suToken)) throw new Error('Primero hay que cerrar esa sesión');
      olvidados.add(suToken);
    },
    /** Las que hay que mirar, con su motivo (014). Se pone la lista y ya. */
    marcadas: [] as MarcadaDelServidor[],
    /** Hasta qué `version` las revisó el dueño. */
    revisadasHasta: 0,
    /** Cuántas da cada página de marcadas, como el servidor de verdad. */
    marcadasPorPagina: 20,
    /** Quien usa esta app no es el dueño: las dos rutas de marcadas y la del resumen del dueño dan 403. */
    esVendedor: false,
    /** Lo que contestan las dos rutas del resumen (015); `null`: se quedan sin conexión. */
    resumen: null as ResumenDueno | null,
    /** Los gastos de la bodega (016), en el orden en que se anotaron. Se pone la lista y ya. */
    gastos: [] as GastoDelServidor[],
    /** Las compras del mes, como las muestra el servidor: también las que anotó un vendedor (023). */
    comprasDelDueno: [] as Compra[],
    /** Los `id` de las anuladas (023): ya no salen en la lista, y anularlas otra vez es 200. */
    comprasAnuladas: new Map<string, { compra: Compra; resto: boolean }>(),
    /** Los productos que alguien contó después de sus compras: anular no los resta (023). */
    contadosDespues: new Set<string>(),
    /** Cuántos da cada página de gastos y de compras, como el servidor de verdad. */
    gastosPorPagina: 50,
    /** Los que se anotaron y no se quitaron: `[concepto, monto, fecha]`. */
    gastosVivos() {
      return servidor.gastos.filter((g) => !g.quitado).map((g) => [g.concepto, g.monto, g.fecha]);
    },
    /** Las fotos que guarda el servidor: su identificador y sus bytes (019). */
    fotos: new Map<string, Uint8Array>(),
    /** Cuántas fotos admite una bodega. */
    topeDeFotos: 3000,
    /** Otro celular le pone esa foto: sube la `version` y no la `edicion`. */
    otroCelularPoneFoto(producto: string, foto: string, bytes: Uint8Array): Producto {
      const antes = servidor.producto(producto).foto ?? null;
      return exito<Producto>(deFotos.poner(producto, foto, antes, bytes));
    },
    /** Los identificadores de las fotos que se pidieron, en orden. */
    fotosPedidas() {
      return servidor.de('ver_foto').map((p) => p.ruta.split('/').pop()!);
    },
    /** `[foto, antes]` de cada `PUT` de una foto, en orden. */
    fotosPuestas() {
      return servidor
        .de('poner_foto')
        .map((p) => [p.ruta.split('/').pop()!, new URL(p.url).searchParams.get('antes')]);
    },
    /** Qué rutas del resumen se pidieron, en orden. */
    resumenes() {
      return servidor.pedidos
        .map((p) => p.operacion)
        .filter((o) => o === 'ver_resumen' || o === 'ver_resumen_dueno');
    },
    /** Los `despues_de` de cada pedido de marcadas, en orden; `null`, la primera página. */
    paginasDeMarcadas() {
      return servidor
        .de('ver_ventas_marcadas')
        .map((p) => new URL(p.url).searchParams.get('despues_de'));
    },
    /** Los `hasta` que se enviaron al revisar, en orden. */
    revisiones() {
      return servidor.de('revisar_ventas_marcadas').map((p) => Number(p.cuerpo?.hasta));
    },
    /** Las hechas más de 3 días después del cierre: si no habían entrado, 422 con su mensaje (014). */
    fueraDePlazo: new Set<string>(),
    /** Con qué token salió cada `PUT` de una venta, en orden: `[venta, token]`. */
    entregadas() {
      return servidor
        .de('vender')
        .map((p) => [p.ruta.split('/').pop()!, p.autorizacion?.replace('Bearer ', '')]);
    },
    /** El WhatsApp de quien alquila la app; `null`, sin configurar (021). */
    contacto: '900000009' as string | null,
    /** Uno de antes de la 021: sus dos rutas no existen y no dice `celulares_cerrados`. */
    esAnterior: false,
    /** Lo que `ver_suscripcion` le contesta al dueño (022). Sin decir otra, al día y lejos de vencer. */
    suscripcion: AL_DIA,
    /** La bodega está en «Solo ver»: va en la lista, y las operaciones que anotan dan 403. */
    soloVer: false,
    /** Uno de antes de la 022: no dice `solo_ver` y no tiene la ruta del plan. */
    sinPlan: false,
    /** Ya llegó al tope de marcadas: una venta nueva espera, con 429, mientras siga en «Solo ver». */
    topeDeMarcadas: false,
    /** Hechas más de 3 días después de quedar en «Solo ver»: 422 mientras siga (022). */
    fueraDeSoloVer: new Set<string>(),
    /** Vence: queda en «Solo ver», y su plan lo dice. */
    vence(suscripcion: MiSuscripcion) {
      servidor.suscripcion = suscripcion;
      servidor.soloVer = true;
    },
    /** El administrador activa ese plan. */
    activan(suscripcion: MiSuscripcion) {
      servidor.suscripcion = suscripcion;
      servidor.soloVer = false;
    },
    /**
     * Los vendedores de la bodega (023). Se pone la lista y ya. `null`: un servidor de antes, que no dice el
     * `rol` al entrar; la lista que da está vacía.
     */
    vendedores: null as Vendedor[] | null,
    /** Cuántos con acceso permite el plan: 10 o, en Básico, 0. */
    topeDeVendedores: 10,
    /** El que piden «Agregar» y «Dar un código». */
    pinDelDueno: '480216',
    /** Números que ya tienen cuenta en otra bodega. */
    conOtraCuenta: new Set<string>(),
    /** Los pedidos a rutas del dueño, como «GET /v1/dueno/resumen»: la app de un vendedor no hace ninguno. */
    delDueno() {
      return servidor.pedidos
        .filter((p) => p.ruta.startsWith('/v1/dueno/'))
        .map((p) => `${p.metodo} ${p.ruta}`);
    },
    /** El código que creó el administrador para ese celular, con sus 12 cifras juntas (021). */
    crearCodigo(celular: string, codigo: string, creado: number) {
      deCodigos.crear(celular, { codigo, creado });
    },
    /** Otro celular entra en la bodega, sin mirar el tope. */
    entraOtro(celular: CelularAbierto) {
      servidor.celulares = [...servidor.celulares, celular];
    },
    /** Sin internet: mientras sea `true`, ningún pedido llega (ni gasta las respuestas puestas). */
    cortado: false,
    /** Cuántos da cada página de `listar_productos`; 200 en el servidor de verdad. */
    porPagina: 200,
    /** El `desde` de cada pedido de la lista, en orden. */
    desdes() {
      return servidor
        .de('listar_productos')
        .map((p) => Number(new URL(p.url).searchParams.get('desde') ?? 0));
    },
    /** Lo mismo con los clientes. */
    desdesDeClientes() {
      return servidor
        .de('listar_clientes')
        .map((p) => Number(new URL(p.url).searchParams.get('desde') ?? 0));
    },
    /** El cliente como está ahora en el servidor. */
    cliente(id: string): Cliente {
      return deClientes.buscar(id)!;
    },
    /** Las filas del libro de la cuenta, de ese cliente o de todos. */
    cuentas(id?: string) {
      return deClientes.movimientos(id);
    },
    /** Otro celular crea a un cliente. */
    otroCelularAgrega(id: string, nombre: string, celular: string | null = null): Cliente {
      return exito<Cliente>(deClientes.crear(id, { nombre, celular }));
    },
    /** Otro celular corrige su nombre o su celular: sube la `edicion`. */
    otroCelularCorrige(id: string, cambios: Partial<DatosCliente>): Cliente {
      const { nombre, celular, edicion } = servidor.cliente(id);
      return exito<Cliente>(deClientes.corregir(id, { nombre, celular, ...cambios, edicion }));
    },
    /**
     * Otro celular le fía ese monto, en céntimos: deja su venta de «Otro monto» y su movimiento, y
     * sube la deuda. Devuelve el identificador de la venta.
     */
    otroCelularFia(id: string, total: number, hora = Date.now()): string {
      const venta = deOtro();
      servidor.yaTenia(venta, {
        lineas: [{ modo: 'otro', monto: total }],
        pago: { medio: 'fiado', cliente_id: id },
        total,
        hora,
        reloj: Date.now(),
      });
      return venta;
    },
    /**
     * Otro celular le cobra ese monto, en céntimos: deja su pago, y su redondeo si toca. Devuelve el
     * identificador del pago (011).
     */
    otroCelularPaga(
      id: string,
      monto: number,
      medio: MedioDeCobro = 'efectivo',
      hora = Date.now(),
    ): string {
      const pago = deOtro();
      exito(deClientes.pagar(id, pago, { monto, medio }, hora));
      return pago;
    },
    /** Otro celular del dueño anula ese pago (011). */
    otroCelularAnulaPago(pago: string) {
      exito(deClientes.anularPago(pago, {}));
    },
    /** Ese pago ya había entrado y el celular no lo supo (011). `datos`, como viajaron. */
    yaPago(cliente: string, pago: string, datos: DatosPago) {
      exito(deClientes.pagar(cliente, pago, datos));
    },
    /** Lo que ahora contestaría a esa página de su cuenta; sirve para una que llega tarde. */
    cuentaDe(id: string, despuesDe: string | null = null): Respuesta {
      return deClientes.cuenta(id, despuesDe);
    },
    /** Los `despues_de` de cada pedido de una cuenta, en orden; `null`, la primera página. */
    paginasDeCuenta() {
      return servidor.de('ver_cuenta').map((p) => new URL(p.url).searchParams.get('despues_de'));
    },
    /**
     * Otro celular crea o cambia un producto: sube la `version` de la bodega y, si ya existía,
     * su `edicion`. Devuelve cómo quedó.
     */
    otroCelular(cambios: Partial<Producto> & { id: string }): Producto {
      const actual = lista().find((p) => p.id === cambios.id);
      const quedo = {
        stock: 0,
        contado: false,
        ...actual,
        // Si le cambia la forma, el stock queda como dice «Pasar de unidad a kilo, o al revés».
        ...(actual && cambios.se_vende_por
          ? libro.cambiarForma(actual, cambios.se_vende_por)
          : {}),
        ...cambios,
        version: versionSiguiente(),
        edicion: (actual?.edicion ?? 0) + 1,
      } as Producto;
      poner(quedo);
      return quedo;
    },
    /** El producto como está ahora en el servidor. */
    producto(id: string): Producto {
      return lista().find((p) => p.id === id)!;
    },
    /**
     * El stock cambia sin que nadie edite el producto (una venta vieja, una anulación): sube
     * solo la `version`.
     */
    otroCelularMueve(id: string, cambios: Pick<Partial<Producto>, 'stock' | 'contado'>): Producto {
      return subir({ ...servidor.producto(id), ...cambios });
    },
    /** Otro celular anota una llegada: suma, y queda en el libro, en compras y en costos. */
    otroCelularRecibe(
      id: string,
      cuanto: { cantidad: number; pagado?: number; proveedor?: string; precio?: number },
    ): Producto {
      const { cantidad, pagado, proveedor, precio } = cuanto;
      const llegada = { producto_id: id, se_vende_por: servidor.producto(id).se_vende_por, cantidad };
      libro.recibir(
        deOtro(),
        { llegada: { ...llegada, precio }, pagado, proveedor },
        true,
      );
      return servidor.producto(id);
    },
    /** Otro celular lo cuenta: queda en `hay`, con su fila en el libro. */
    otroCelularCuenta(id: string, hay: number): Producto {
      const { se_vende_por, stock, contado } = servidor.producto(id);
      const motivo = contado ? ('conteo' as const) : null;
      libro.corregir(deOtro(), { producto_id: id, se_vende_por, habia: stock, hay, motivo });
      return servidor.producto(id);
    },
    /** Deja anotado que `cantidad` costaron `pagado`, en la forma en que hoy se vende. */
    ponerCosto(id: string, pagado: number, cantidad: number) {
      libro.anotarCosto(id, { pagado, cantidad }, servidor.producto(id).se_vende_por);
    },
    /** El costo que vale ahora, sin dividir; `null` si no se sabe. */
    costo(id: string) {
      return libro.vigente(id, servidor.producto(id).se_vende_por);
    },
    /** Las filas del libro de stock, de ese producto o de todos. */
    movimientos(id?: string) {
      return libro.movimientos(id);
    },
    /** Las filas de `compras`. */
    compras() {
      return libro.compras;
    },
    /** Las ventas guardadas, una por identificador (006). */
    ventas() {
      return ventas.ventas();
    },
    /**
     * Las ventas que hoy el servidor no puede guardar: a cada una le da siempre 503, y a las
     * demás no. Se pone aquí el `id` que devolvió `confirmar`.
     */
    trabadas: new Set<string>(),
    /** Las filas de `anulaciones` (009). */
    anulaciones() {
      return ventas.anulaciones();
    },
    /** Otro celular la anula: el suyo ya no lo sabe hasta que pregunte. */
    otroCelularAnula(id: string) {
      const respuesta = ventas.anular(id, { hora: Date.now() }, 'otro celular');
      if (typeof respuesta !== 'object' || respuesta.status !== 201) {
        throw new Error(`No se pudo anular: ${JSON.stringify(respuesta)}`);
      }
    },
    /** Lo que ahora contestaría a esa página, la primera sin `despuesDe`; sirve para una que llega tarde. */
    listaDe(
      dia = diaEnLima(Date.now()),
      despuesDe?: string,
    ): { status: number; cuerpo: VentasDelDia } {
      const respuesta = ventas.listar(
        new URLSearchParams({ dia, ...(despuesDe ? { despues_de: despuesDe } : {}) }),
      );
      return respuesta as { status: number; cuerpo: VentasDelDia };
    },
    /** Los `[dia, despues_de]` de cada pedido de la lista de ventas, en orden. */
    paginasPedidas() {
      return servidor.de('listar_ventas').map((p) => {
        const { searchParams } = new URL(p.url);
        return [searchParams.get('dia'), searchParams.get('despues_de')];
      });
    },
    /** Los identificadores de los `PUT` de ventas, en el orden en que salieron. */
    enviadas() {
      return servidor.de('vender').map((p) => p.ruta.split('/').pop()!);
    },
    /** Esa venta ya había entrado y el celular no lo supo. `datos`, como viajaron. */
    yaTenia(id: string, datos: DatosVenta) {
      const respuesta = ventas.vender(id, datos);
      if (typeof respuesta !== 'object' || respuesta.status !== 201) {
        throw new Error(`El servidor no aceptó la venta: ${JSON.stringify(respuesta)}`);
      }
    },
    /** Otro celular vende esas unidades o esos gramos: el stock baja y queda su venta. */
    otroCelularVende(id: string, cantidad: number): Producto {
      const { precio, se_vende_por } = servidor.producto(id);
      const ahora = Date.now();
      const linea: LineaQueLlega =
        se_vende_por === 'kilo'
          ? { modo: 'peso', producto_id: id, gramos: cantidad, precio }
          : { modo: 'unidad', producto_id: id, cantidad, precio };
      servidor.yaTenia(deOtro(), {
        lineas: [linea],
        pago: { medio: 'tarjeta' },
        total: calcular(linea).importe,
        hora: ahora,
        reloj: ahora,
      });
      return servidor.producto(id);
    },
    /** Las próximas respuestas de una operación; después vuelve a la normal. */
    responder(operacion: CualOperacion, ...respuestas: (Puesta | Promise<Puesta>)[]) {
      colas.set(operacion, [...(colas.get(operacion) ?? []), ...respuestas]);
    },
    /** Olvida las respuestas puestas que nadie usó. */
    sinRespuestasPuestas() {
      colas.clear();
    },
    /** La próxima respuesta no llega hasta llamar a la función devuelta. */
    retener(operacion: CualOperacion) {
      let soltar: (respuesta: Puesta) => void = () => {};
      servidor.responder(
        operacion,
        new Promise<Puesta>((resolver) => {
          soltar = resolver;
        }),
      );
      return (respuesta: Puesta) => soltar(respuesta);
    },
    de(operacion: CualOperacion) {
      return servidor.pedidos.filter((p) => p.operacion === operacion);
    },
  };

  /** Los tokens cerrados, con el mensaje de su motivo. */
  const cerrados = new Map<string, string>();
  /** De esos, los que ya no sirven ni para entregar. */
  const olvidados = new Set<string>();
  let ultimoToken = TOKEN;
  let entradas = 0;
  /** `OTRO_TOKEN` mientras sirva; si ya se cerró, uno que nunca se dio. */
  const tokenNuevo = () => {
    if (!cerrados.has(OTRO_TOKEN)) return OTRO_TOKEN;
    entradas += 1;
    return token(entradas);
  };
  const deCelulares = libroDeCelulares({
    lista: () => servidor.celulares,
    poner(celulares) {
      servidor.celulares = celulares;
    },
    tope: () => servidor.tope,
    entraUnVendedor: () => servidor.entraUnVendedor,
    nuevoId: () => deOtro(),
  });
  const deMarcadas = libroDeMarcadas({
    // Anularla en «Venta» también se ve aquí.
    lista: () => {
      const anuladas = new Set(ventas.anulaciones().map((a) => a.venta));
      return servidor.marcadas.map((m) =>
        anuladas.has(m.venta.id) ? { ...m, venta: { ...m.venta, anulada: true } } : m,
      );
    },
    revisadasHasta: () => servidor.revisadasHasta,
    ponerRevisadas(hasta) {
      servidor.revisadasHasta = hasta;
    },
    porPagina: () => servidor.marcadasPorPagina,
    esVendedor: () => servidor.esVendedor,
  });
  const lista = () => servidor.productos as Producto[];
  // Una sola cuenta por bodega: la suben los productos y los clientes.
  const versionSiguiente = () =>
    [...lista(), ...servidor.clientes].reduce((mayor, { version }) => Math.max(mayor, version), 0) +
    1;
  /** Lo que devolvió, o la prueba está mal armada. */
  const exito = <T>(respuesta: Respuesta): T => {
    if (typeof respuesta !== 'object' || respuesta.status >= 300) {
      throw new Error(`El otro celular no pudo: ${JSON.stringify(respuesta)}`);
    }
    return respuesta.cuerpo as T;
  };
  const poner = (producto: Producto) => {
    servidor.productos = [...lista().filter((p) => p.id !== producto.id), producto];
  };
  const subir = (producto: Producto) => {
    const quedo = { ...producto, version: versionSiguiente() };
    poner(quedo);
    return quedo;
  };
  const buscarProducto = (id: string) => lista().find((p) => p.id === id);
  const libro = libroDeStock({ buscar: buscarProducto, poner: subir });
  const ventas = libroDeVentas({
    buscar: buscarProducto,
    restar: (...que) => libro.vender(...que),
    devolver: (fila) => libro.devolver(fila),
    seConto: (...que) => libro.seConto(...que),
    buscarCliente: (id) => deClientes.buscar(id),
    fiar: (...que) => void deClientes.fiar(...que),
    devolverFiado: (venta) => deClientes.devolverFiado(venta),
  });
  const deGastos = libroDeGastos({
    gastos: () => servidor.gastos,
    poner(gastos) {
      servidor.gastos = gastos;
    },
    compras: () => servidor.comprasDelDueno,
    ponerCompras(compras) {
      servidor.comprasDelDueno = compras;
    },
    anuladas: servidor.comprasAnuladas,
    restar(compra) {
      const producto = buscarProducto(compra.producto_id);
      if (!producto) throw new Error(`Falta en \`productos\` el de la compra de ${compra.nombre}`);
      const resta =
        !servidor.contadosDespues.has(producto.id) &&
        producto.se_vende_por === compra.se_vende_por;
      if (resta) subir({ ...producto, stock: producto.stock - compra.cantidad });
      return resta;
    },
    producto: buscarProducto,
    porPagina: () => servidor.gastosPorPagina,
  });
  const deFotos = libroDeFotos({
    productos: lista,
    poner: subir,
    fotos: servidor.fotos,
    tope: () => servidor.topeDeFotos,
  });
  let movimientos = 0;
  const deClientes = libroDeClientes({
    lista: () => servidor.clientes,
    poner(cliente) {
      const quedo = { ...cliente, version: versionSiguiente() };
      servidor.clientes = [...servidor.clientes.filter((c) => c.id !== quedo.id), quedo];
      return quedo;
    },
    porPagina: () => ({
      clientes: servidor.clientesPorPagina,
      movimientos: servidor.movimientosPorPagina,
    }),
    nuevoId: () => uuid(500_000 + (movimientos += 1)),
  });
  const deCodigos = libroDeCodigos();
  /** Los tokens de un vendedor: con ellos, las rutas del dueño dan 403. */
  const tokensDeVendedor = new Set<string>();
  const deVendedores = libroDeVendedores({
    lista: () => servidor.vendedores ?? [],
    poner(vendedores) {
      servidor.vendedores = vendedores;
    },
    tope: () => servidor.topeDeVendedores,
    pin: () => servidor.pinDelDueno,
    pinErrado: () => error(403, 'pin_actual_errado', MENSAJE.pinActualErrado),
    ajenos: servidor.conOtraCuenta,
    soloVer: () => servidor.soloVer,
    enSoloVer: () => error(403, 'solo_ver', MENSAJE.soloVer),
    crearCodigo: (celular, codigo) => deCodigos.crear(celular, { codigo, creado: Date.now() }),
  });
  /** El `rol` de quien abre esa sesión; un servidor de antes no lo dice. */
  function rolAlEntrar(suToken: string, celular = ''): { rol?: Rol } {
    if (servidor.vendedores === null) return {};
    const esDueno = !deVendedores.de(celular);
    if (esDueno) tokensDeVendedor.delete(suToken);
    else tokensDeVendedor.add(suToken);
    return { rol: esDueno ? 'dueno' : 'vendedor' };
  }
  let codigosPropios = 0;
  let ajenos = 0;
  /** Los identificadores que ponen los otros celulares. */
  const deOtro = () => uuid(600_000 + (ajenos += 1));

  const comoDueno = (producto: Producto): ProductoDueno => ({
    producto,
    costo: libro.vigente(producto.id, producto.se_vende_por),
  });
  /** Las rutas del dueño responden el producto con su costo; los errores, igual que las otras. */
  const paraElDueno = (respuesta: Respuesta): Respuesta =>
    typeof respuesta === 'object' && respuesta.status < 300
      ? { status: respuesta.status, cuerpo: comoDueno(respuesta.cuerpo as Producto) }
      : respuesta;

  /** valores.md, «Lo que cambió»: los de `version` mayor, y los que empaten con el último. */
  function pagina(desde: number) {
    const faltan = lista()
      .filter((p) => p.version > desde)
      .sort((a, b) => a.version - b.version);
    let cuantos = Math.min(servidor.porPagina, faltan.length);
    while (cuantos > 0 && faltan[cuantos]?.version === faltan[cuantos - 1]!.version) cuantos += 1;
    return {
      productos: faltan.slice(0, cuantos),
      hay_mas: cuantos >= servidor.porPagina,
      ...(servidor.sinPlan || servidor.esAnterior ? {} : { solo_ver: servidor.soloVer }),
    };
  }

  /** valores.md, «Al guardar», sin los 422 de forma: la app no debe llegar a enviar esos. */
  function guardar(
    id: string,
    datos: DatosProducto,
    costo: number | null = null,
    costoVisto: DatosProductoDueno['costo_visto'] = null,
  ): Respuesta {
    const actual = lista().find((p) => p.id === id);
    if (datos.edicion != null && !actual) {
      return error(404, 'producto_no_existe', MENSAJE.productoNoExiste);
    }
    const escrito = datos.codigo?.replace(/[\s-]/g, '') || undefined;
    const codigo = escrito?.length === 12 ? `0${escrito}` : escrito;
    const mostrado = (forma: Producto['se_vende_por']) => {
      const vigente = libro.vigente(id, forma);
      return vigente && costoMostrado(vigente, forma);
    };
    const mismoProducto =
      actual &&
      actual.nombre === datos.nombre &&
      actual.se_vende_por === datos.se_vende_por &&
      actual.precio === datos.precio &&
      // 017: los dos cuentan en «los mismos datos».
      (actual.minimo ?? null) === (datos.minimo ?? null) &&
      (actual.vence ?? null) === (datos.vence ?? null) &&
      (codigo ? codigo === actual.codigo : actual.codigo.startsWith('2'));
    const otroCosto = actual && costo !== null && costo !== mostrado(actual.se_vende_por);
    const igual =
      mismoProducto &&
      !otroCosto &&
      (datos.edicion != null || (datos.stock ?? null) === libro.stockAlCrear(id));
    if (igual) return { status: 200, cuerpo: actual };
    if (actual && datos.edicion !== actual.edicion) return choque('producto_cambiado', actual);
    // Al editar sin cambiar de forma, quien escribe un costo tiene que haber visto el de ahora.
    if (otroCosto && actual.se_vende_por === datos.se_vende_por) {
      const vigente = libro.vigente(id, actual.se_vende_por);
      const loVio =
        costoVisto?.pagado === vigente?.pagado && costoVisto?.cantidad === vigente?.cantidad;
      if (!loVio) return choque('producto_cambiado', actual);
      // Cambiar solo el costo no sube `edicion` ni `version`.
      if (mismoProducto) {
        const uno = unoDe(actual.se_vende_por);
        libro.anotarCosto(id, { pagado: costo, cantidad: uno }, actual.se_vende_por);
        return { status: 200, cuerpo: actual };
      }
    }
    const otro = lista().find((p) => p.id !== id && p.codigo === codigo);
    if (otro) return choque('codigo_repetido', otro);
    if (codigo?.startsWith('2') && codigo !== actual?.codigo) {
      return error(422, 'codigo_de_otra_tienda', MENSAJE.codigoDeOtraTienda);
    }
    const propio = () =>
      actual?.codigo.startsWith('2')
        ? actual.codigo
        : conControl(`200000${String((codigosPropios += 1)).padStart(6, '0')}`);
    const base: Producto = {
      id,
      codigo: codigo ?? propio(),
      nombre: datos.nombre,
      se_vende_por: datos.se_vende_por,
      precio: datos.precio,
      ...(datos.minimo == null ? {} : { minimo: datos.minimo }),
      ...(datos.vence == null ? {} : { vence: datos.vence }),
      // 019: guardar el producto no toca la foto.
      ...(actual?.foto == null ? {} : { foto: actual.foto }),
      stock: 0,
      contado: false,
      version: versionSiguiente(),
      edicion: (actual?.edicion ?? 0) + 1,
    };
    const quedo = actual
      ? { ...base, ...libro.cambiarForma(actual, datos.se_vende_por) }
      : libro.crear(base, datos.stock);
    if (costo !== null && costo !== mostrado(datos.se_vende_por)) {
      libro.anotarCosto(id, { pagado: costo, cantidad: unoDe(datos.se_vende_por) }, datos.se_vende_por);
    }
    poner(quedo);
    return { status: actual ? 200 : 201, cuerpo: quedo };
  }

  function recibirVenta(id: string, datos: DatosVenta): Respuesta {
    if (servidor.trabadas.has(id)) return error(503, 'no_disponible', MENSAJE.noDisponible);
    const yaEntro = ventas.ventas().some((venta) => venta.id === id);
    if (!yaEntro && servidor.fueraDePlazo.has(id)) {
      return error(422, 'venta_invalida', MENSAJE.fueraDePlazo);
    }
    // 022, «Ventas que llegan»: primero lo que no entra y al final lo que espera.
    if (!yaEntro && servidor.soloVer && servidor.fueraDeSoloVer.has(id)) {
      return error(422, 'venta_invalida', MENSAJE.tardeEnSoloVer);
    }
    if (!yaEntro && servidor.soloVer && servidor.topeDeMarcadas) {
      return error(429, 'ventas_en_espera', MENSAJE.ventasEnEspera);
    }
    return ventas.vender(id, datos);
  }

  /** Lo que ya entró antes de vencer da su 200 de siempre: un pago, y un gasto que sigue. */
  function yaHabiaEntrado({ operacion, ruta }: Pedido): boolean {
    const id = ruta.split('/').pop();
    if (operacion === 'registrar_pago') return deClientes.movimientos().some((m) => m.id === id);
    return operacion === 'anotar_gasto' && servidor.gastos.some((g) => g.id === id);
  }

  /** Lo que un token cerrado puede saber de su venta: que entró y por cuánto (014). */
  function sinDatos(respuesta: Respuesta): Respuesta {
    if (typeof respuesta !== 'object' || respuesta.status >= 300) return respuesta;
    const { id, total } = respuesta.cuerpo as { id: string; total: number };
    return { status: respuesta.status, cuerpo: { id, total, productos: [] } };
  }

  function normal(pedido: Pedido): Respuesta {
    const suToken = pedido.autorizacion?.replace('Bearer ', '') ?? '';
    const motivo = cerrados.get(suToken);
    if (motivo !== undefined) {
      if (pedido.operacion !== 'vender' || olvidados.has(suToken)) {
        return error(401, 'sesion_cerrada', motivo);
      }
      return sinDatos(
        recibirVenta(pedido.ruta.split('/').pop()!, pedido.cuerpo as unknown as DatosVenta),
      );
    }
    // Las de las specs de antes miran `esVendedor` una por una, más abajo.
    const esVendedor =
      tokensDeVendedor.has(suToken) || (servidor.esVendedor && servidor.vendedores !== null);
    if (esVendedor && pedido.ruta.startsWith('/v1/dueno/')) {
      return error(403, 'solo_dueno', MENSAJE.soloDueno);
    }
    const esDeGastos = [
      'anotar_gasto', 'quitar_gasto', 'ver_gastos', 'ver_compras', 'completar_compra', 'anular_compra',
    ];
    if (servidor.esVendedor && esDeGastos.includes(pedido.operacion)) {
      return error(403, 'solo_dueno', MENSAJE.soloDueno);
    }
    // El de verdad lo mira al final, después de sus 404, 409 y 422. Aquí no hace falta: la app no debe
    // llegar a enviar eso.
    if (servidor.soloVer && ANOTAN.includes(pedido.operacion) && !yaHabiaEntrado(pedido)) {
      return error(403, 'solo_ver', MENSAJE.soloVer);
    }
    switch (pedido.operacion) {
      case 'ver_vendedores':
        return servidor.esVendedor
          ? error(403, 'solo_dueno', MENSAJE.soloDueno)
          : deVendedores.ver();
      case 'agregar_vendedor':
        return deVendedores.agregar(pedido.ruta.split('/').pop()!, pedido.cuerpo ?? {});
      case 'dar_codigo_a_vendedor':
        return deVendedores.darCodigo(pedido.ruta.split('/').at(-2)!, pedido.cuerpo ?? {});
      case 'quitar_vendedor':
        return deVendedores.quitar(pedido.ruta.split('/').pop()!);
      case 'ver_suscripcion':
        if (servidor.sinPlan || servidor.esAnterior) return { status: 404, texto: '' };
        return servidor.esVendedor
          ? error(403, 'solo_dueno', MENSAJE.soloDueno)
          : { status: 200, cuerpo: servidor.suscripcion };
      case 'anotar_gasto':
        return deGastos.anotar(
          pedido.ruta.split('/').pop()!,
          pedido.cuerpo as unknown as DatosGasto,
        );
      case 'quitar_gasto':
        return deGastos.quitar(pedido.ruta.split('/').at(-2)!);
      case 'ver_gastos':
        return deGastos.verGastos(new URL(pedido.url).searchParams);
      case 'ver_compras':
        return deGastos.verCompras(new URL(pedido.url).searchParams);
      case 'completar_compra':
        return deGastos.completar(
          pedido.ruta.split('/').at(-2)!,
          pedido.cuerpo as unknown as DatosDeCompra,
        );
      case 'anular_compra':
        return deGastos.anular(pedido.ruta.split('/').at(-2)!);
      case 'registrar_bodega':
        return {
          status: 201,
          cuerpo: {
            token: TOKEN,
            bodega: { id: pedido.ruta.split('/').pop(), nombre: pedido.cuerpo?.nombre },
            ...rolAlEntrar(TOKEN),
          },
        };
      case 'ingresar': {
        const { cerrar_los_demas } = (pedido.cuerpo ?? {}) as { cerrar_los_demas?: unknown };
        const loDice = cerrar_los_demas === true && !servidor.esAnterior;
        const otros = servidor.celulares.filter((c) => !c.este);
        const cierra = loDice && !servidor.entraUnVendedor;
        if (cierra) servidor.celulares = servidor.celulares.filter((c) => c.este);
        const lleno = deCelulares.entrar(pedido.cuerpo ?? {});
        if (lleno) return lleno;
        ultimoToken = tokenNuevo();
        return {
          status: 201,
          cuerpo: {
            token: ultimoToken,
            bodega: BODEGA,
            ...rolAlEntrar(ultimoToken, pedido.cuerpo?.celular),
            ...(loDice ? { celulares_cerrados: cierra ? otros.length : 0 } : {}),
          },
        };
      }
      case 'ayuda':
        if (servidor.esAnterior) return { status: 404, texto: '' };
        return { status: 200, cuerpo: { whatsapp: servidor.contacto } };
      case 'crear_pin_con_codigo': {
        if (servidor.esAnterior) return { status: 404, texto: '' };
        const usado = deCodigos.usar(pedido.cuerpo ?? {});
        if ('rechazo' in usado) return usado.rechazo;
        // Se cierran, y ni entregan, todas las de esa persona; la de esta app también, si es suya.
        const celular = pedido.cuerpo?.celular;
        const esDeUnVendedor = deVendedores.de(celular ?? '') !== undefined;
        for (const suyo of [TOKEN, OTRO_TOKEN, ultimoToken]) {
          if (esDeUnVendedor && !tokensDeVendedor.has(suyo)) continue;
          cerrados.set(suyo, MENSAJE.pinRestablecido);
          olvidados.add(suyo);
        }
        if (!esDeUnVendedor) servidor.celulares = [];
        deVendedores.entro(celular ?? '');
        deCelulares.entrar(pedido.cuerpo ?? {});
        ultimoToken = tokenNuevo();
        return {
          status: 201,
          cuerpo: {
            token: ultimoToken,
            bodega: BODEGA,
            restablecido: usado.creado,
            ...rolAlEntrar(ultimoToken, celular),
          },
        };
      }
      case 'ver_celulares':
        return deCelulares.ver();
      case 'cerrar_celular':
        return deCelulares.cerrar(pedido.ruta.split('/').pop()!);
      case 'salir':
      case 'cambiar_pin':
        return { status: 204 };
      case 'listar_productos': {
        const desde = Number(new URL(pedido.url).searchParams.get('desde') ?? 0);
        return { status: 200, cuerpo: pagina(desde) };
      }
      case 'guardar_producto':
        return guardar(
          pedido.ruta.split('/').pop()!,
          pedido.cuerpo as unknown as DatosProducto,
        );
      case 'ver_producto_dueno': {
        const actual = lista().find((p) => p.id === pedido.ruta.split('/').pop());
        return actual
          ? { status: 200, cuerpo: comoDueno(actual) }
          : error(404, 'producto_no_existe', MENSAJE.productoNoExiste);
      }
      case 'guardar_producto_dueno': {
        const { datos, costo, costo_visto } = pedido.cuerpo as unknown as DatosProductoDueno;
        const id = pedido.ruta.split('/').pop()!;
        return paraElDueno(guardar(id, datos, costo ?? null, costo_visto ?? null));
      }
      case 'recibir_mercaderia_dueno':
        return paraElDueno(
          libro.recibir(
            pedido.ruta.split('/').pop()!,
            pedido.cuerpo as unknown as DatosLlegadaDueno,
            true,
          ),
        );
      case 'recibir_mercaderia':
        return libro.recibir(
          pedido.ruta.split('/').pop()!,
          { llegada: pedido.cuerpo as unknown as DatosLlegadaDueno['llegada'] },
          false,
        );
      case 'corregir_stock':
        return libro.corregir(
          pedido.ruta.split('/').pop()!,
          pedido.cuerpo as unknown as DatosCorreccion,
        );
      case 'vender':
        return recibirVenta(
          pedido.ruta.split('/').pop()!,
          pedido.cuerpo as unknown as DatosVenta,
        );
      case 'ver_resumen':
        return servidor.resumen
          ? { status: 200, cuerpo: servidor.resumen.resumen }
          : 'sin_conexion';
      case 'ver_resumen_dueno':
        if (servidor.esVendedor) return error(403, 'solo_dueno', MENSAJE.soloDueno);
        return servidor.resumen ? { status: 200, cuerpo: servidor.resumen } : 'sin_conexion';
      case 'ver_ventas_marcadas':
        return deMarcadas.ver(new URL(pedido.url).searchParams.get('despues_de'));
      case 'revisar_ventas_marcadas':
        return deMarcadas.revisar(Number(pedido.cuerpo?.hasta));
      case 'listar_ventas':
        return ventas.listar(new URL(pedido.url).searchParams);
      case 'ver_venta':
        return ventas.ver(pedido.ruta.split('/').pop()!);
      case 'anular_venta':
        return ventas.anular(
          pedido.ruta.split('/').at(-2)!,
          pedido.cuerpo as unknown as { hora: number },
          'este celular',
        );
      case 'listar_clientes':
        return deClientes.listar(Number(new URL(pedido.url).searchParams.get('desde') ?? 0));
      case 'crear_cliente':
        return deClientes.crear(
          pedido.ruta.split('/').pop()!,
          pedido.cuerpo as unknown as DatosCliente,
        );
      case 'corregir_cliente':
        return deClientes.corregir(
          pedido.ruta.split('/').pop()!,
          pedido.cuerpo as unknown as DatosClienteDueno,
        );
      case 'ver_cuenta':
        return deClientes.cuenta(
          pedido.ruta.split('/').at(-2)!,
          new URL(pedido.url).searchParams.get('despues_de'),
        );
      case 'registrar_pago':
        return deClientes.pagar(
          pedido.ruta.split('/').at(-3)!,
          pedido.ruta.split('/').pop()!,
          pedido.cuerpo as unknown as DatosPago,
        );
      // 018: como con los nombres apagados. La prueba que quiera un nombre lo pone con `responder`.
      case 'buscar_nombre':
        return { status: 200, cuerpo: { nombre: null } };
      case 'crear_etiquetas':
        return { status: 200, texto: PDF };
      case 'poner_foto': {
        const [producto, , foto] = pedido.ruta.split('/').slice(-3) as [string, string, string];
        const antes = new URL(pedido.url).searchParams.get('antes');
        return deFotos.poner(producto, foto, antes, pedido.bytes!);
      }
      case 'quitar_foto': {
        const [producto, , foto] = pedido.ruta.split('/').slice(-3) as [string, string, string];
        return deFotos.quitar(producto, foto);
      }
      case 'ver_foto':
        return deFotos.ver(pedido.ruta.split('/').pop()!);
      case 'anular_pago':
        return deClientes.anularPago(pedido.ruta.split('/').at(-2)!, pedido.cuerpo ?? {});
    }
  }

  globalThis.fetch = (async (entrada: RequestInfo | URL, opciones?: RequestInit) => {
    const request = new Request(entrada, opciones);
    const crudo = new Uint8Array(await request.arrayBuffer());
    const ruta = request.url.replace(/^[a-z]+:\/\/[^/]+/, '').replace(/\?.*$/, '');
    const declarada = buscarRuta(request.method, ruta);
    if (!declarada) {
      servidor.violaciones.push(`${request.method} ${ruta}: no está en cliente/openapi.json`);
      return new Response('', { status: 404 });
    }
    // Una foto no es texto: se guarda tal como llegó.
    const esFoto = declarada.operationId === 'poner_foto';
    const texto = esFoto ? '' : new TextDecoder().decode(crudo);
    const pedido: Pedido = {
      operacion: declarada.operationId as CualOperacion,
      metodo: request.method,
      url: request.url,
      ruta,
      autorizacion: request.headers.get('authorization'),
      tipo: request.headers.get('content-type'),
      cuerpo: texto ? (JSON.parse(texto) as Record<string, string>) : null,
      texto,
      bytes: esFoto ? crudo : null,
    };
    servidor.pedidos.push(pedido);
    servidor.violaciones.push(...revisar(pedido, declarada), ...revisarConsulta(pedido));
    if (servidor.cortado) throw new TypeError('Network request failed');

    const puesta = await (colas.get(pedido.operacion)?.shift() ?? 'normal');
    const respuesta = puesta === 'normal' ? normal(pedido) : puesta;
    if (respuesta === 'se_pierde') {
      normal(pedido);
      throw new TypeError('Network request failed');
    }
    if (respuesta === 'sin_conexion') throw new TypeError('Network request failed');
    if (respuesta === 'colgado') {
      return new Promise<Response>((_, fallar) => {
        const signal = opciones?.signal ?? request.signal;
        signal?.addEventListener('abort', () => fallar(new Error('Aborted')));
      });
    }
    if (respuesta.bytes) {
      return new Response(respuesta.bytes as Uint8Array<ArrayBuffer>, {
        status: respuesta.status,
        headers: { 'content-type': 'image/jpeg' },
      });
    }
    const cuerpo =
      respuesta.texto ??
      (respuesta.cuerpo === undefined ? null : JSON.stringify(respuesta.cuerpo));
    return new Response(cuerpo, {
      status: respuesta.status,
      headers: {
        'content-type': respuesta.texto === undefined ? 'application/json' : 'text/html',
      },
    });
  });

  return servidor;
}

/** Lo que la app escribe en el registro o muestra en una ventana de aviso. */
let espias: { mock: { calls: unknown[][] } }[] = [];

/** El catálogo guarda la lista en memoria: cada prueba empieza como una app recién abierta. */
function cerrarElCatalogo() {
  try {
    // Con `require`, para que las pruebas de la 002 y la 003 no dependan de que exista.
    const catalogo = jest.requireActual<{ cerrarCatalogo: () => void }>(
      '../../productos/catalogo',
    );
    catalogo.cerrarCatalogo();
  } catch (fallo) {
    if (!String(fallo).includes("Cannot find module '../../productos/catalogo'")) throw fallo;
  }
}

/** Lo mismo con lo que entrega un celular sin sesión (014). Mientras el archivo no exista, nada. */
function cerrarLaEntrega() {
  try {
    jest
      .requireActual<{ cerrarEntrega: () => void }>('../../ventas/entrega')
      .cerrarEntrega();
  } catch (fallo) {
    if (!String(fallo).includes("Cannot find module '../../ventas/entrega'")) throw fallo;
  }
}

/**
 * Lo mismo con la venta a medias y la cola, que `ventas.ts` tiene en memoria. Mientras el archivo
 * no exista no hace nada.
 */
export function cerrarLasVentas() {
  cerrarLaEntrega();
  let ventas: { cerrarVentas?: () => void };
  try {
    ventas = jest.requireActual('../../ventas/ventas');
  } catch (fallo) {
    if (String(fallo).includes("Cannot find module '../../ventas/ventas'")) return;
    throw fallo;
  }
  if (!ventas.cerrarVentas) {
    throw new Error('Falta exportar `cerrarVentas` de ventas.ts, como `cerrarCatalogo`');
  }
  ventas.cerrarVentas();
}

/** Lo que un proceso de la app deja al morir: ni temporizadores ni oyentes de `AppState`. */
export function olvidarElProceso() {
  const ahora = Date.now();
  jest.clearAllTimers();
  // `clearAllTimers` también devuelve la hora al principio de la prueba.
  jest.setSystemTime(ahora);
  cambiosDeEstado.mockClear();
}

/** Deja todo como en un celular recién instalado. */
export function prepararCelular() {
  cerrarElCatalogo();
  cerrarLasVentas();
  vaciarSqlite();
  permiso.actual = 'dado';
  permiso.respuesta = 'dado';
  permiso.pedidos = 0;
  camara.actual = null;
  olvidarTomadas();
  ponerEstado('active');
  almacen.clear();
  almacenado.length = 0;
  demora.ms = 0;
  fallas.leer.clear();
  fallas.guardar.clear();
  fallas.borrar.clear();
  creados = 0;
  cambiosDeEstado.mockClear();
  espias = (['log', 'info', 'warn', 'error', 'debug'] as const).map((metodo) =>
    jest.spyOn(console, metodo),
  );
  espias.push(jest.spyOn(Alert, 'alert'));
  return instalarServidor();
}

// ---------------------------------------------------------------- usar la app como una persona

export const abrirApp = () => renderRouter('./src/app');

export const avanzar = (ms: number) => act(() => jest.advanceTimersByTimeAsync(ms));

/** El `currentState` simulado de React Native es una función: se deja como en un celular. */
const ponerEstado = (estado: AppStateStatus) => {
  (AppState as unknown as { currentState: AppStateStatus }).currentState = estado;
};

/** El `AppState` simulado de React Native anota quién se suscribió. */
const cambiosDeEstado = (
  AppState as unknown as {
    addEventListener: jest.Mock<void, [string, (estado: AppStateStatus) => void]>;
  }
).addEventListener;

/**
 * La app pasa a segundo plano y vuelve `segundos` después: la hora real avanza, pero los
 * temporizadores no corren mientras tanto. Luego pasa un segundo con la app a la vista.
 */
export async function volverDelFondo(segundos: number) {
  await cambiarEstado('background');
  jest.setSystemTime(Date.now() + segundos * 1000);
  await cambiarEstado('active');
  await avanzar(1000);
}

/** La app pasa a segundo plano (`background`) o vuelve a la vista (`active`). */
export const cambiarEstado = (estado: AppStateStatus) =>
  act(() => {
    ponerEstado(estado);
    for (const [evento, oyente] of cambiosDeEstado.mock.calls) {
      if (evento === 'change') oyente(estado);
    }
  });

/** El botón o enlace con ese nombre en la pantalla a la vista. */
export const tocable = (nombre: string) =>
  waitFor(() => {
    const hallados = [
      ...screen.queryAllByRole('button', { name: nombre }),
      ...screen.queryAllByRole('link', { name: nombre }),
    ];
    if (hallados.length !== 1) {
      throw new Error(`Se ven ${hallados.length} botones o enlaces «${nombre}», no 1`);
    }
    return hallados[0]!;
  });

export async function tocar(nombre: string) {
  await fireEvent.press(await tocable(nombre));
}

/** La casilla de texto que el lector de pantalla llama así. */
export const campo = (etiqueta: string) =>
  waitFor(() => {
    const hallados = screen.queryAllByLabelText(etiqueta).filter((e) => e.type === 'TextInput');
    if (hallados.length !== 1) {
      throw new Error(`Se ven ${hallados.length} campos «${etiqueta}», no 1`);
    }
    return hallados[0]!;
  });

export async function escribir(etiqueta: string, texto: string) {
  await fireEvent.changeText(await campo(etiqueta), texto);
}

export const escrito = async (etiqueta: string) => (await campo(etiqueta)).props.value as unknown;

export type DatosRegistro = { nombre: string; celular: string; pin: string; repetido?: string };
export const REGISTRO = { nombre: 'Bodega inventada', celular: '900480317', pin: '480216' };

export async function llenarRegistro(datos: DatosRegistro = REGISTRO) {
  await escribir('Nombre de tu bodega', datos.nombre);
  await escribir('Tu celular', datos.celular);
  await escribir('Crea un PIN de 6 números', datos.pin);
  await escribir('Repite el PIN', datos.repetido ?? datos.pin);
}

export async function irARegistro() {
  await abrirApp();
  await tocar('Empezar');
  await campo('Nombre de tu bodega');
}

export async function irAIngreso() {
  await abrirApp();
  await tocar('Ya tengo cuenta');
  await campo('Tu PIN');
}

export async function llenarIngreso(celular = '900480317', pin = '480216') {
  await escribir('Tu celular', celular);
  await escribir('Tu PIN', pin);
}

/**
 * 006: al entrar se llega a «Inicio» (solo ahí está «Ajustes») y la lista está en «Productos».
 */
export async function irALaLista() {
  await tocable('Ajustes');
  await tocar('Productos');
}

/** Con la sesión guardada: de «Inicio» a Ajustes. */
export async function irAAjustes() {
  await abrirApp();
  await tocar('Ajustes');
  await tocable('Cambiar mi PIN');
}

export async function irACambiarPin() {
  await irAAjustes();
  await tocar('Cambiar mi PIN');
  await campo('Tu PIN de ahora');
}

export async function llenarCambio(actual = '480216', nuevo = '135790', repetido = nuevo) {
  await escribir('Tu PIN de ahora', actual);
  await escribir('Tu PIN nuevo', nuevo);
  await escribir('Repite tu PIN nuevo', repetido);
}

/** El ingreso con ese número, respondido con 429 y esa espera: queda el celular bloqueado. */
export const bloqueo = (segundos: number) =>
  error(429, 'demasiados_intentos', MENSAJE.demasiados, segundos);

// ---------------------------------------------------------------- lo que queda a la vista

type Nodo = string | { type: string; props: Record<string, unknown>; children: Nodo[] | null };

/** Todo lo que se puede leer o escuchar: textos, nombres accesibles, avisos y registros. */
function textosExpuestos(): string[] {
  const textos: string[] = [];
  const andar = (nodo: Nodo) => {
    if (typeof nodo === 'string') return void textos.push(nodo);
    const { props } = nodo;
    for (const clave of ['accessibilityLabel', 'accessibilityHint', 'aria-label', 'title']) {
      if (typeof props[clave] === 'string') textos.push(props[clave]);
    }
    textos.push(JSON.stringify(props.accessibilityValue ?? ''));
    // El valor de una casilla oculta con puntos no se ve.
    if (nodo.type === 'TextInput' && !props.secureTextEntry && typeof props.value === 'string') {
      textos.push(props.value);
    }
    // Un texto partido en trozos se lee seguido.
    const hijos = nodo.children ?? [];
    if (hijos.every((h) => typeof h === 'string')) textos.push(hijos.join(''));
    hijos.forEach(andar);
  };
  let arbol: Nodo | Nodo[] | null = null;
  try {
    arbol = screen.toJSON();
  } catch {
    // Las pruebas del cliente no dibujan ninguna pantalla.
  }
  for (const nodo of [arbol ?? []].flat()) andar(nodo);

  return [...textos, ...registrado()];
}

/** Lo que la app escribió en la consola o mostró en una ventana de aviso. */
export const registrado = (): string[] =>
  espias
    .flatMap((espia) => espia.mock.calls)
    .map((llamada) =>
      llamada.map((a) => (a instanceof Error ? a.message : JSON.stringify(a))).join(' '),
    );

export function expuestoEnAlgunLado(secreto: string): string[] {
  return textosExpuestos().filter((t) => t.replace(/\s/g, '').includes(secreto));
}

/**
 * Los textos con un monto que podría partirse en dos renglones: «S/» y su cifra con un espacio
 * común, y no con el que no corta (spec 006, plan.md, «Pantallas»). `getByText` y `getByRole`
 * leen los dos espacios igual, así que solo esto nota la diferencia. Los mensajes del servidor
 * llegan con el espacio común y no cuentan.
 */
export const montosQueSeCortan = () =>
  textosExpuestos().filter(
    (t) => /S\/ [0-9]/.test(t) && !Object.values(MENSAJE).some((m) => t.includes(m)),
  );

// ---------------------------------------------------------------- medidas (CA-15)

type Estilo = Record<string, unknown>;
const estiloDe = (e: TestInstance): Estilo =>
  (StyleSheet.flatten(e.props.style as never) ?? {}) as Estilo;

/** Los elementos de la pantalla a la vista (las de atrás en la pila no cuentan). */
export function aLaVista(): TestInstance[] {
  const todos: TestInstance[] = [];
  const andar = (e: TestInstance) => {
    if (e.type === 'RNSScreen' && e.props['aria-hidden'] === true) return;
    if (estiloDe(e).display === 'none') return;
    todos.push(e);
    for (const hijo of e.children) if (typeof hijo !== 'string') andar(hijo);
  };
  if (screen.root) andar(screen.root);
  return todos;
}

export const elementosTocables = () =>
  aLaVista().filter(
    (e) =>
      e.props.accessible !== false &&
      (e.type === 'TextInput' ||
        ['onPress', 'onClick', 'onResponderRelease'].some((p) => typeof e.props[p] === 'function')),
  );

const texto = (e: TestInstance): string =>
  e.children.map((h) => (typeof h === 'string' ? h : texto(h))).join('');

const nombreDe = (e: TestInstance): string => {
  const etiqueta = (e.props['aria-label'] ?? e.props.accessibilityLabel) as string | undefined;
  if (etiqueta) return etiqueta.trim();
  return e.type === 'TextInput' ? '' : texto(e).trim();
};

export const nombresTocables = () => elementosTocables().map(nombreDe);

/** «S/» y su cifra van con un espacio que no corta: aquí se lee como uno común. */
export const conEspacioComun = (leido: string) => leido.replace(/\u00a0/g, ' ');

/** Los textos de los avisos (`role` de alerta) de la pantalla a la vista. */
export const avisos = () =>
  aLaVista()
    .filter((e) => e.props.accessibilityRole === 'alert' || e.props.role === 'alert')
    .map((e) => conEspacioComun(texto(e)));

/** Lo que en la pantalla a la vista se dice ocupado. */
export const ocupados = () =>
  aLaVista()
    .filter((e) => (e.props.accessibilityState as { busy?: boolean } | undefined)?.busy)
    .map(nombreDe);

const numero = (v: unknown) => (typeof v === 'number' ? v : undefined);

function medida(e: TestInstance, lado: 'height' | 'width'): number | undefined {
  const estilo = estiloDe(e);
  const [a, b, minimo] =
    lado === 'height' ? ['top', 'bottom', 'minHeight'] : ['left', 'right', 'minWidth'];
  const propias = [numero(estilo[lado]), numero(estilo[minimo])].filter((v) => v !== undefined);
  if (propias.length) return Math.max(...propias);
  // Una casilla que cubre todo su marco mide lo que mide el marco.
  const cubre =
    estilo.position === 'absolute' &&
    (estilo.inset === 0 || (estilo[a] === 0 && estilo[b] === 0));
  return cubre && e.parent ? medida(e.parent, lado) : undefined;
}

function margenDeToque(e: TestInstance, lado: 'height' | 'width'): number {
  const slop = e.props.hitSlop as number | Record<string, number> | undefined;
  if (typeof slop === 'number') return 2 * slop;
  const [a, b] = lado === 'height' ? ['top', 'bottom'] : ['left', 'right'];
  return (slop?.[a] ?? 0) + (slop?.[b] ?? 0);
}

/** Lo que se toca y no llega a 48 × 48. Sin ancho fijo se admite solo si lleva texto. */
export function tocablesChicos(): string[] {
  const chicos: string[] = [];
  for (const e of elementosTocables()) {
    const nombre = nombreDe(e) || e.type;
    const alto = medida(e, 'height');
    if (alto === undefined) chicos.push(`${nombre}: sin height ni minHeight`);
    else if (alto + margenDeToque(e, 'height') < 48) chicos.push(`${nombre}: alto ${alto}`);
    const ancho = medida(e, 'width');
    if (ancho !== undefined && ancho + margenDeToque(e, 'width') < 48) {
      chicos.push(`${nombre}: ancho ${ancho}`);
    }
    if (ancho === undefined && e.type !== 'TextInput' && !texto(e).trim()) {
      chicos.push(`${nombre}: solo icono y sin width ni minWidth`);
    }
  }
  return chicos;
}

/** Textos con letra de menos de 14. Sin `fontSize`, React Native usa 14. */
export function letrasChicas(): string[] {
  const chicas: string[] = [];
  for (const e of aLaVista()) {
    const escribeAlgo = e.type === 'TextInput' || e.children.some((h) => typeof h === 'string');
    if (!escribeAlgo) continue;
    let tamano: number | undefined;
    for (let n: TestInstance | null = e; n && tamano === undefined; n = n.parent) {
      tamano = numero(estiloDe(n).fontSize);
    }
    if ((tamano ?? 14) < 14) chicas.push(`${texto(e) || nombreDe(e)}: ${tamano}`);
  }
  return chicas;
}
