// La venta a medias y las que faltan enviar (spec 006; contrato/valores.md, «En el celular» y
// «Envío»). Se ven desde la memoria y `ventas.db` las conserva.
import {
  type CodigoError,
  type DatosVenta,
  type Pago,
  type Producto,
  type SesionAbierta,
  vender,
} from '@mi-bodega/cliente';
import { randomUUID } from 'expo-crypto';
import type { SQLiteDatabase } from 'expo-sqlite';
import { AppState } from 'react-native';

import {
  centimos,
  cuentaDe,
  MONTO_MAXIMO,
  vuelto,
  type Centimos,
} from '../calculo';
import { direccionDelServidor } from '../conexion/direccion';
import {
  anotarContacto,
  antesDeCadaBajada,
  guardarClientes,
  guardarEnCatalogo,
  perderSesion,
  suscribirCatalogo,
  verCatalogo,
} from '../productos/catalogo';
import { crearFila } from '../productos/fila';
import { abrirArchivo, type Archivo } from './archivo';
import {
  type Cuanto,
  entenderLinea,
  esDe,
  fallaDe,
  importeDe,
  type Linea,
  paraEnviarla,
} from './lineas';
import { type Permiso, permisoDe } from './permiso';

export type PorEnviar = {
  id: string;
  lineas: Linea[];
  pago: Pago;
  total: Centimos;
  hora: number;
  /** La última vez el servidor contestó, pero ni la aceptó ni la rechazó. */
  trabada: boolean;
  /** Si su última respuesta fue `ventas_en_espera`: lo que dijo el servidor. Va en lugar de lo de siempre. */
  enEspera?: string;
};
export type NoAceptada = Omit<PorEnviar, 'trabada' | 'enEspera'> & {
  mensaje: string;
  /** La persona ya la escribió en su cuaderno. */
  anotada: boolean;
  /** El servidor ya tenía ese identificador, con otros datos: la suya es la que vale. */
  enCuentas?: true;
};

export type Ventas = {
  /** La venta a medias. */
  lineas: Linea[];
  /** Sin `id`, la dejó la app de la 008: no se sabe cuál es. `anulada`, solo desde este celular. */
  ultima: {
    id?: string;
    anulada?: true;
    total: Centimos;
    vuelto: Centimos;
    hora: number;
    /** No dice a quién. */
    fiado?: true;
  } | null;
  /** La venta a medias es de hace rato: hay que preguntar antes de seguir. */
  olvidada: { desde: number; productos: number; total: Centimos } | null;
  /** De la más antigua a la más nueva, como `noAceptadas`. */
  porEnviar: PorEnviar[];
  noAceptadas: NoAceptada[];
  /** Un archivo no se pudo leer y podía tener ventas por enviar. */
  ilegible: boolean;
  /** Con una sesión: cuántas faltan enviar de otras bodegas. No se envían con ella. */
  deOtras: number;
  /** Si se puede empezar una venta. Terminar la que está a medias se puede siempre. */
  permiso: Permiso;
};

/** La venta a medias como se guarda. `cambio` es la hora del último. */
type Actual = { id: string; lineas: Linea[]; cambio: number };

/** Lo que se envía de una venta confirmada, menos `reloj`, y los nombres de sus productos. */
type Confirmada = { lineas: Linea[]; pago: Pago; total: Centimos; hora: number };
type EnCola = Confirmada & {
  id: string;
  /** Por qué no la aceptó el servidor. `null`: falta enviarla. */
  rechazo: string | null;
  trabada: boolean;
  enEspera?: string;
  /** Se guarda en `datos`, como `enCuentas`. */
  anotada: boolean;
  enCuentas?: true;
};

/** Con qué token se entregan las ventas de cada bodega cuando no hay sesión. */
type Pase = { bodega: string; token: string };
/**
 * Con qué se entrega, del pase más nuevo al más antiguo. `hay_sesion`: entonces lo envía ella.
 * `no_se_pudo_leer`: se prueba otra vez.
 */
export type ConQueEntregar = Pase[] | 'hay_sesion' | 'no_se_pudo_leer';
/** Si se cortó por no haber conexión, y cuántas de las que pueden salir faltan. */
export type Quedaron = { sinRed: boolean; cuantas: number };
/** Lo que hace falta para entregar sin sesión (spec 014). */
type Entregando = {
  leerPases: () => Promise<ConQueEntregar>;
  /** `null`: todavía no se leyeron. */
  pases: Pase[] | null;
  /** El token de cada venta de la cola que tiene pase. */
  tokens: Map<string, string>;
  /** Los que el servidor ya no recibe: no se insiste. */
  noSirven: Set<string>;
  entregadas: number;
};

/** Las ventas de una sesión. Al salir o cambiar de cuenta se crea otro. */
type Abierto = {
  /** `null`: sin sesión, solo se entrega. */
  sesion: SesionAbierta | null;
  entrega: Entregando | null;
  actual: Actual;
  /** Mientras se confirma, la venta está aquí y no en `actual`. */
  confirmando: { venta: Actual; resultado: Promise<{ id: string } | 'fallo'> } | null;
  /** De la más antigua a la más nueva. */
  cola: EnCola[];
  /** Los identificadores de las que no se pudieron enviar; al final, la que falló hace menos. */
  fallaron: string[];
  /** La de «Probar otra vez»: alguien la está mirando y va antes que todas. */
  pedida: string | null;
  /** Las que se anularon desde aquí: el archivo pudo no leerse a tiempo para marcar la última. */
  anuladas: Set<string>;
  /** Ya se leyó el archivo. */
  leido: boolean;
  recorrido: Promise<void> | null;
  /** Cómo terminó el último recorrido, con sesión o sin ella. */
  quedaron: Quedaron | null;
  dejarDeSeguir: () => void;
};

/** Solo con una sesión se vende. */
type ConSesion = Abierto & { sesion: SesionAbierta };

const LINEAS_MAXIMAS = 200;
const HACE_RATO_MS = 3 * 60 * 60 * 1000;
/** Con estos códigos el servidor no la aceptará nunca. */
const DEFINITIVOS: CodigoError[] = [
  'pedido_invalido',
  'producto_no_existe',
  'cliente_no_existe',
  'venta_invalida',
  'venta_ya_guardada',
];

const NINGUNA: Actual = { id: '', lineas: [], cambio: 0 };
const VACIO: Ventas = {
  lineas: [],
  ultima: null,
  olvidada: null,
  porEnviar: [],
  noAceptadas: [],
  ilegible: false,
  deOtras: 0,
  permiso: permisoDe(null, false, 0),
};

let visto = VACIO;
// Todo lo que llega tarde compara el suyo con este: si ya es otro, se descarta.
let abierto: Abierto | null = null;
const tieneSesion = (mio: Abierto | null): mio is ConSesion => !!mio?.sesion;
const conSesion = (): ConSesion | null => (tieneSesion(abierto) ? abierto : null);
const suscritos = new Set<() => void>();

export const verVentas = (): Ventas => visto;
/** La sesión de esas ventas; siempre el mismo objeto mientras no se cierre. */
export const sesionDeVentas = (): SesionAbierta | null => abierto?.sesion ?? null;

export function suscribirVentas(avisar: () => void): () => void {
  suscritos.add(avisar);
  return () => {
    suscritos.delete(avisar);
  };
}

const alEntrar = new Set<() => void>();

/** Avisa de cada venta de este celular que entró a las cuentas. */
export function suscribirEntradas(avisar: () => void): () => void {
  alEntrar.add(avisar);
  return () => {
    alEntrar.delete(avisar);
  };
}

function publicar(mio: Abierto, cambios: Partial<Ventas>) {
  if (mio !== abierto) return;
  visto = { ...visto, ...cambios };
  suscritos.forEach((avisar) => avisar());
}

const comoSeVe = ({ actual }: Abierto) => ({
  lineas: actual.lineas,
  olvidada: olvidadaDe(actual),
});

const colaQueSeVe = ({ cola }: Abierto) => ({
  porEnviar: cola.filter((venta) => venta.rechazo === null),
  noAceptadas: cola.flatMap(({ id, lineas, pago, total, hora, rechazo, anotada, enCuentas }) =>
    rechazo === null
      ? []
      : [
          {
            ...{ id, lineas, pago, total, hora, mensaje: rechazo, anotada },
            ...(enCuentas ? { enCuentas } : {}),
          },
        ],
  ),
});

function cambiarEnCola(
  mio: Abierto,
  id: string,
  cambios: Partial<Pick<EnCola, 'rechazo' | 'trabada' | 'enEspera' | 'anotada' | 'enCuentas'>>,
) {
  mio.cola = mio.cola.map((venta) => (venta.id === id ? { ...venta, ...cambios } : venta));
  publicar(mio, colaQueSeVe(mio));
}

/** Termina al leer lo guardado; lo que falta enviar sale después. */
export async function abrirVentas(sesion: SesionAbierta): Promise<void> {
  let mio = abierto;
  if (mio?.sesion?.token !== sesion.token) {
    cerrarVentas();
    const oyente = AppState.addEventListener('change', (estado) => {
      if (estado === 'active') revisarVenta();
    });
    mio = abierto = nuevo(sesion, null, () => oyente.remove());
    // Quien espera la sesión no depende de que el archivo se pueda leer.
    publicar(mio, {});
  }
  await leer(mio);
}

const nuevo = (
  sesion: Abierto['sesion'],
  entrega: Abierto['entrega'],
  dejarDeSeguir: () => void,
): Abierto => ({
  sesion,
  entrega,
  actual: NINGUNA,
  confirmando: null,
  cola: [],
  fallaron: [],
  pedida: null,
  anuladas: new Set(),
  leido: false,
  recorrido: null,
  quedaron: null,
  dejarDeSeguir,
});

/**
 * Sin sesión: lee las ventas del celular y envía las de las bodegas con pase, cada una con el suyo.
 * Termina al leerlas; el envío sigue después. Con las ventas de una sesión abiertas no hace nada.
 * `seguir` dice cuándo probar de nuevo, y devuelve cómo dejar de hacerlo.
 */
export async function abrirSinSesion(
  leerPases: Entregando['leerPases'],
  seguir: () => () => void,
): Promise<void> {
  if (tieneSesion(abierto)) return;
  abierto ??= nuevo(
    null,
    {
      leerPases,
      pases: null,
      tokens: new Map(),
      noSirven: new Set(),
      entregadas: 0,
    },
    seguir(),
  );
  const mio = abierto;
  void enviarPendientes();
  await leer(mio);
}

/** Deja de entregar y olvida lo que hay en memoria. Las ventas de una sesión no se tocan. */
export function cerrarSinSesion(): void {
  if (abierto && !abierto.sesion) cerrarVentas();
}

/** En qué va la entrega sin sesión, o `null` si no se está entregando. */
export function verAvance() {
  if (!abierto?.entrega) return null;
  const mio = abierto;
  const { cola, recorrido } = mio;
  const faltan = cola.filter((venta) => venta.rechazo === null);
  const alEntrar = faltan.filter((venta) => tokenDe(mio, venta) === undefined).length;
  return {
    faltan: faltan.length,
    entregadas: abierto.entrega.entregadas,
    /** De las que faltan, las que no pueden salir hasta que alguien entre. */
    alEntrar,
    enviando: alEntrar < faltan.length && recorrido !== null,
  };
}

/** Cómo terminó el último recorrido. Es el mismo objeto mientras no cambie; se olvida con la sesión. */
export const verQuedaron = (): Quedaron | null => abierto?.quedaron ?? null;

/** Deja de enviar y olvida lo que hay en memoria, con sesión o entregando. El archivo queda. */
export function cerrarVentas(): void {
  abierto?.dejarDeSeguir();
  abierto = null;
  visto = VACIO;
  suscritos.forEach((avisar) => avisar());
  void enFila(async () => {
    await archivo?.db.closeAsync();
    archivo = null;
  });
}

/** Al salir de la cuenta: se borran la venta a medias y la última. Las que faltan enviar quedan. */
export async function olvidarVentaActual(): Promise<void> {
  const mio = abierto;
  await enFila(async () => {
    archivo ??= await abrirArchivo();
    await archivo.db.execAsync('DELETE FROM actual; DELETE FROM ultima');
  });
  if (!mio) return;
  mio.actual = NINGUNA;
  publicar(mio, { ...comoSeVe(mio), ultima: null });
}

// ---------------------------------------------------------------- la venta a medias

/** Los importes de esas líneas, para `cuentaDe`. */
export const importesDe = (lineas: Linea[]): Centimos[] => lineas.map(importeDe);

const montoExacto = (lineas: Linea[]) => cuentaDe(importesDe(lineas), 'tarjeta').montoExacto;

function olvidadaDe({ lineas, cambio }: Actual): Ventas['olvidada'] {
  if (lineas.length === 0 || Math.abs(Date.now() - cambio) < HACE_RATO_MS) return null;
  return { desde: cambio, productos: lineas.length, total: montoExacto(lineas) };
}

/** Al final si su `clave` es nueva; si no, en el lugar de la que había. */
const poner = (lineas: Linea[], nueva: Linea): Linea[] =>
  lineas.some((l) => l.clave === nueva.clave)
    ? lineas.map((l) => (l.clave === nueva.clave ? nueva : l))
    : [...lineas, nueva];

/** Como `poner`, pero las unidades de un mismo producto se suman. */
function sumar(lineas: Linea[], nueva: Linea): Linea[] {
  const habia = lineas.find((l) => l.clave === nueva.clave);
  if (habia?.modo !== 'unidad' || nueva.modo !== 'unidad') return poner(lineas, nueva);
  // Sigue con el precio que tenía: es el que ya se le dijo al cliente.
  return poner(lineas, { ...habia, cantidad: habia.cantidad + nueva.cantidad });
}

/** Lo guardado y lo que se agregó sin haberlo leído. Si lo guardado es de hace rato, se pregunta. */
function juntar(guardada: Actual, nueva: Actual): Actual {
  if (guardada.lineas.length === 0) return nueva;
  if (nueva.lineas.length === 0) return guardada;
  return {
    id: guardada.id,
    lineas: nueva.lineas.reduce(sumar, guardada.lineas),
    cambio: olvidadaDe(guardada) ? guardada.cambio : nueva.cambio,
  };
}

/** La venta queda con esas líneas, se ve enseguida y se guarda. */
function cambiar(mio: ConSesion, lineas: Linea[]) {
  mio.actual =
    lineas.length > 0
      ? { id: mio.actual.id || randomUUID(), lineas, cambio: Date.now() }
      : NINGUNA;
  publicar(mio, comoSeVe(mio));
  guardarActual(mio);
}

/** Por qué no entró: la venta quedó como estaba. */
type Tope = 'tope_lineas' | 'tope_total' | NonNullable<ReturnType<typeof fallaDe>>;

function topeDe(lineas: Linea[]): Tope | null {
  if (lineas.length > LINEAS_MAXIMAS) return 'tope_lineas';
  const falla = lineas.map(fallaDe).find((f) => f !== null);
  return falla ?? (montoExacto(lineas) > MONTO_MAXIMO ? 'tope_total' : null);
}

function cambiarSiCabe(mio: ConSesion, lineas: Linea[]): 'listo' | Tope {
  const tope = topeDe(lineas);
  if (tope) return tope;
  cambiar(mio, lineas);
  return 'listo';
}

/** La venta a la que se agrega, o por qué no se puede. `sin_permiso`: no se puede empezar otra. */
function paraAgregar(): ConSesion | 'olvidada' | 'sin_permiso' {
  revisarVenta();
  // Sin sesión no hay a quién venderle: la pantalla ya está yendo al ingreso.
  const mio = conSesion();
  if (!mio || visto.olvidada) return 'olvidada';
  const vacia = mio.actual.lineas.length === 0;
  return vacia && visto.permiso.estado !== 'puede' ? 'sin_permiso' : mio;
}

const deProducto = (clave: string, { id, nombre, precio }: Producto) => ({
  clave,
  producto_id: id,
  nombre,
  precio: centimos(precio),
});

/** Suma 1. Si no contesta «listo», la venta no cambió. */
export function agregar(
  producto: Producto,
): 'listo' | 'por_kilo' | 'olvidada' | 'sin_permiso' | Tope {
  const mio = paraAgregar();
  if (typeof mio === 'string') return mio;
  if (producto.se_vende_por === 'kilo') return 'por_kilo';
  const una: Linea = { ...deProducto(producto.id, producto), modo: 'unidad', cantidad: 1 };
  return cambiarSiCabe(mio, sumar(mio.actual.lineas, una));
}

const lineaCon = (clave: string) => conSesion()?.actual.lineas.find((l) => l.clave === clave);

/**
 * Agrega una línea por kilo, o cambia la que ya tiene esa `clave`: dos toques no hacen dos. Al
 * cambiarla sigue con su precio, y no se mira la forma, el permiso ni si es de hace rato.
 */
export function guardarPesada(
  clave: string,
  producto: Producto,
  cuanto: Cuanto,
): 'listo' | 'por_unidad' | 'olvidada' | 'sin_permiso' | Tope {
  const habia = lineaCon(clave);
  const mio = habia ? conSesion() : paraAgregar();
  if (!mio) return 'olvidada';
  if (typeof mio === 'string') return mio;
  if (!habia && producto.se_vende_por === 'unidad') return 'por_unidad';
  const nueva: Linea = { ...deProducto(clave, producto), ...cuanto };
  if (habia && habia.modo !== 'otro' && habia.producto_id === producto.id) {
    nueva.precio = habia.precio;
  }
  return cambiarSiCabe(mio, poner(mio.actual.lineas, nueva));
}

/** «Otro monto»: lo agrega, o cambia el que ya tiene esa `clave`. */
export function guardarOtroMonto(
  clave: string,
  monto: Centimos,
): 'listo' | 'olvidada' | 'sin_permiso' | Tope {
  const mio = lineaCon(clave) ? conSesion() : paraAgregar();
  if (!mio) return 'olvidada';
  if (typeof mio === 'string') return mio;
  return cambiarSiCabe(mio, poner(mio.actual.lineas, { clave, modo: 'otro', monto }));
}

export function quitarLinea(clave: string): void {
  const mio = conSesion();
  if (!mio || !lineaCon(clave)) return;
  cambiar(
    mio,
    mio.actual.lineas.filter((l) => l.clave !== clave),
  );
}

/** Mira si la venta a medias ya es de hace rato y si se puede empezar otra. */
export function revisarVenta(): void {
  const mio = conSesion();
  if (!mio) return;
  const olvidada = olvidadaDe(mio.actual);
  if (!olvidada !== !visto.olvidada) publicar(mio, { olvidada });
  revisarPermiso();
}

// Solo el permiso: con la pregunta, Cobrar se cerraría sola a las 3 horas.
suscribirCatalogo(revisarPermiso);

/** Si es el mismo no avisa: las pantallas se repintarían sin parar. */
function revisarPermiso() {
  const mio = conSesion();
  if (!mio) return;
  const { conexion, fallo, soloVer } = verCatalogo();
  const permiso = permisoDe(conexion, fallo?.estado === 'sin_conexion', Date.now(), soloVer);
  if (JSON.stringify(permiso) !== JSON.stringify(visto.permiso)) publicar(mio, { permiso });
}

/** «Seguir con esta venta»: cuenta como un cambio. */
export function seguirConLaVenta(): void {
  const mio = conSesion();
  if (mio) cambiar(mio, mio.actual.lineas);
}

/** La línea por unidad de ese producto. Con 0 se quita. */
export function cambiarCantidad(productoId: string, cantidad: number): 'listo' | Tope {
  const habia = lineaCon(productoId);
  const mio = conSesion();
  if (!mio || habia?.modo !== 'unidad') return 'listo';
  if (cantidad > 0) {
    return cambiarSiCabe(mio, poner(mio.actual.lineas, { ...habia, cantidad }));
  }
  quitarLinea(productoId);
  return 'listo';
}

/**
 * Todas las líneas de ese producto, de la forma en que se vende hoy, pasan a su precio de ahora. Si
 * no contesta «listo», no cambió ninguna. `por_kilo`: solo las hay por unidad, y ya va por kilo.
 */
export function usarPrecio(producto: Producto): 'listo' | 'por_kilo' | Tope {
  const mio = conSesion();
  if (!mio) return 'listo';
  const { lineas } = mio.actual;
  if (!lineas.some((l) => esDe(l, producto))) {
    return producto.se_vende_por === 'kilo' ? 'por_kilo' : 'listo';
  }
  const precio = centimos(producto.precio);
  return cambiarSiCabe(
    mio,
    lineas.map((l) => (esDe(l, producto) ? { ...l, precio } : l)),
  );
}

export function vaciar(): void {
  const mio = conSesion();
  if (mio) cambiar(mio, []);
}

/** Guarda la venta para enviarla. No espera al servidor. Dos toques seguidos guardan una. */
export function confirmar(pago: DatosVenta['pago']): Promise<{ id: string } | 'fallo'> {
  const mio = conSesion();
  if (mio?.confirmando) return mio.confirmando.resultado;
  if (!mio || mio.actual.lineas.length === 0) return Promise.resolve('fallo');
  // Solo se le fía a quien el servidor ya conoce: si no, no la aceptaría nunca.
  if (
    pago.medio === 'fiado' &&
    !verCatalogo().clientes.some((cliente) => cliente.id === pago.cliente_id)
  ) {
    return Promise.resolve('fallo');
  }
  const venta = mio.actual;
  const { total } = cuentaDe(importesDe(venta.lineas), pago.medio);
  // La pantalla no lo deja: cobrar S/ 0.00, menos de lo que es, o más de lo que el servidor acepta.
  const falta = pago.medio === 'efectivo' && pago.paga_con < total;
  if (total === 0 || falta || topeDe(venta.lineas)) {
    return Promise.resolve('fallo');
  }
  mio.actual = NINGUNA;
  const resultado = guardarConfirmada(mio, venta, pago, total);
  mio.confirmando = { venta, resultado };
  return resultado;
}

async function guardarConfirmada(
  mio: ConSesion,
  venta: Actual,
  pago: Pago,
  total: Centimos,
): Promise<{ id: string } | 'fallo'> {
  const { id, lineas } = venta;
  const datos: Confirmada = { lineas, pago, total, hora: Date.now() };
  const ultima = {
    id,
    total,
    vuelto:
      pago.medio === 'efectivo' ? vuelto(total, centimos(pago.paga_con)).monto : centimos(0),
    hora: datos.hora,
    ...(pago.medio === 'fiado' ? { fiado: true as const } : {}),
  };
  const guardada = await enFila(async () => {
    try {
      const { db } = await leerArchivo(mio);
      const bodega = mio.sesion.bodega.id;
      // Todo o nada: si la app muere aquí, la venta sigue a medias o ya está confirmada.
      await db.withTransactionAsync(async () => {
        await db.runAsync(
          'INSERT OR REPLACE INTO cola VALUES (?, ?, ?, NULL)',
          id,
          bodega,
          JSON.stringify(datos),
        );
        await db.runAsync(
          'INSERT OR REPLACE INTO ultima VALUES (?, ?)',
          bodega,
          JSON.stringify(ultima),
        );
        await escribirActual(db, bodega, mio.actual);
      });
    } finally {
      mio.confirmando = null;
    }
  });
  if (!guardada) {
    mio.actual = juntar(venta, mio.actual);
    publicar(mio, comoSeVe(mio));
    return 'fallo';
  }
  mio.cola = [...mio.cola, { ...datos, id, rechazo: null, trabada: false, anotada: false }];
  publicar(mio, { ...comoSeVe(mio), ...colaQueSeVe(mio), ultima });
  void enviarPendientes();
  return { id };
}

/** «Última venta» ya no vale. Si es otra, no hace nada. */
export function marcarAnulada(id: string): void {
  const mio = conSesion();
  if (!mio) return;
  // Sin leer el archivo no se sabe cuál es la última: se marca al leerlo.
  if (!mio.leido) mio.anuladas.add(id);
  const { ultima } = visto;
  if (ultima?.id !== id || ultima.anulada) return;
  publicar(mio, { ultima: { ...ultima, anulada: true } });
  void enFila(async () => {
    await escribirAnulada((await leerArchivo(mio)).db, mio, id);
  });
}

/** Mientras esperaba su turno pudo guardarse otra venta: esa no se toca. */
const escribirAnulada = (db: Archivo['db'], mio: ConSesion, id: string) =>
  db.runAsync(
    `UPDATE ultima SET datos = json_set(datos, '$.anulada', json('true'))
     WHERE bodega = ? AND json_extract(datos, '$.id') = ?`,
    mio.sesion.bodega.id,
    id,
  );

// ---------------------------------------------------------------- el envío

// Lo que baja puede contar ya una venta que el celular cree por enviar: se restaría dos veces.
antesDeCadaBajada(enviarPendientes);

/** Envía lo que falta, o espera al recorrido que ya está en curso. Nunca lanza. */
export function enviarPendientes(): Promise<void> {
  const mio = abierto;
  if (!mio) return Promise.resolve();
  if (!mio.recorrido) {
    mio.recorrido = recorrer(mio)
      .then((sinRed) => {
        const cuantas = queSalen(mio).length;
        if (mio.quedaron?.sinRed === sinRed && mio.quedaron.cuantas === cuantas) return;
        mio.quedaron = { sinRed, cuantas };
        publicar(mio, {});
      })
      .finally(() => {
        mio.recorrido = null;
        if (mio.entrega) publicar(mio, {});
      });
    // «Ingreso» dice si se está enviando.
    if (mio.entrega) publicar(mio, {});
  }
  return mio.recorrido;
}

/** El recorrido que ya está en camino, si hay uno. No empieza otro: no cambia el orden de envío. */
export const envioEnCurso = (): Promise<void> => abierto?.recorrido ?? Promise.resolve();

/** Con qué token sale esa venta. `undefined`: ya no hay con cuál, hasta que alguien entre. */
function tokenDe({ sesion, entrega }: Abierto, { id }: EnCola): string | undefined {
  if (sesion) return sesion.token;
  const suyo = entrega?.tokens.get(id);
  return suyo && !entrega?.noSirven.has(suyo) ? suyo : undefined;
}

/** Las que faltan y tienen con qué token salir. */
const queSalen = (mio: Abierto) =>
  mio.cola.filter((venta) => venta.rechazo === null && tokenDe(mio, venta));

/**
 * Una venta por pedido, y cada una una sola vez. Dos fallos seguidos del servidor lo terminan.
 * Contesta si se cortó por no haber conexión.
 */
async function recorrer(mio: Abierto): Promise<boolean> {
  await leer(mio);
  const probadas = new Set<string>();
  let fallosSeguidos = 0;
  while (mio === abierto && fallosSeguidos < 2) {
    const venta = siguiente(mio, probadas);
    const token = venta && tokenDe(mio, venta);
    if (!token) return false;
    probadas.add(venta.id);
    const resultado = await vender(direccionDelServidor(), token, venta.id, paraEnviar(venta));
    if (mio !== abierto) return false;
    if (resultado.estado === 'listo' || resultado.estado === 'rechazado') anotarContacto(token);

    if (resultado.estado === 'listo') {
      fallosSeguidos = 0;
      // Todo en el mismo instante: así no saltan el stock ni la deuda que se ven.
      mio.cola = mio.cola.filter((v) => v.id !== venta.id);
      if (mio.entrega) mio.entrega.entregadas += 1;
      publicar(mio, colaQueSeVe(mio));
      alEntrar.forEach((avisar) => avisar());
      const { productos, cliente } = resultado.datos;
      void guardarEnCatalogo(token, ...productos);
      if (cliente) void guardarClientes(token, cliente);
      // Si no se puede borrar, se enviará otra vez y el servidor dirá que ya la tiene.
      await enFila(async () => {
        const { db } = await leerArchivo(mio);
        await db.runAsync('DELETE FROM cola WHERE id = ?', venta.id);
      });
    } else if (resultado.estado === 'rechazado' && DEFINITIVOS.includes(resultado.codigo)) {
      fallosSeguidos = 0;
      const rechazo = resultado.mensaje;
      const enCuentas = resultado.codigo === 'venta_ya_guardada';
      cambiarEnCola(mio, venta.id, {
        rechazo,
        trabada: false,
        enEspera: undefined,
        ...(enCuentas ? { enCuentas } : {}),
      });
      await enFila(async () => {
        const { db } = await leerArchivo(mio);
        await db.runAsync(
          enCuentas
            ? "UPDATE cola SET rechazo = ?, datos = json_set(datos, '$.enCuentas', json('true')) WHERE id = ?"
            : 'UPDATE cola SET rechazo = ? WHERE id = ?',
          rechazo,
          venta.id,
        );
      });
    } else if (resultado.estado === 'rechazado' && resultado.codigo === 'sesion_cerrada') {
      if (!mio.entrega) {
        await perderSesion(token, resultado);
        return false;
      }
      // Quedan en el celular. Las de otra bodega pueden salir con el suyo.
      mio.entrega.noSirven.add(token);
      // Con ese token ya no se prueba ninguna.
      mio.cola = mio.cola.map((v) =>
        tokenDe(mio, v) ? v : { ...v, trabada: false, enEspera: undefined },
      );
      publicar(mio, colaQueSeVe(mio));
    } else {
      mio.fallaron = [...mio.fallaron.filter((id) => id !== venta.id), venta.id];
      const trabada = resultado.estado !== 'sin_conexion';
      // Sin conexión no hubo respuesta: vale la de antes.
      const enEspera = trabada ? esperaDe(resultado) : venta.enEspera;
      if (trabada !== venta.trabada || enEspera !== venta.enEspera) {
        cambiarEnCola(mio, venta.id, { trabada, enEspera });
      }
      if (!trabada) return true;
      fallosSeguidos += 1;
    }
  }
  return false;
}

/** Con `ventas_en_espera`, lo que dijo el servidor: entrará cuando se active el plan. */
const esperaDe = (resultado: Awaited<ReturnType<typeof vender>>) =>
  resultado.estado === 'rechazado' && resultado.codigo === 'ventas_en_espera'
    ? resultado.mensaje
    : undefined;

/** Primero la más antigua de las que nunca fallaron; si no hay, la que falló hace más. */
function siguiente(mio: Abierto, probadas: Set<string>): EnCola | undefined {
  const { fallaron, pedida } = mio;
  const quedan = queSalen(mio).filter((venta) => !probadas.has(venta.id));
  return (
    quedan.find((venta) => venta.id === pedida) ??
    quedan.sort((a, b) => fallaron.indexOf(a.id) - fallaron.indexOf(b.id))[0]
  );
}

const paraEnviar = ({ lineas, pago, total, hora }: EnCola): DatosVenta => ({
  lineas: lineas.map(paraEnviarla),
  pago,
  total,
  hora,
  reloj: Date.now(),
});

/**
 * Espera a que se envíe esa, que va antes que las demás. Termina en cuanto se sabe de ella: con una
 * cola larga, el envío sigue varios minutos. También a los `ms`, si se dan.
 */
async function esperarPor(mio: Abierto, id: string, ms?: number): Promise<void> {
  mio.pedida = id;
  const buscar = () => visto.porEnviar.find((venta) => venta.id === id);
  const esa = buscar();
  let dejar = () => {};
  let plazo: ReturnType<typeof setTimeout> | undefined;
  const seSupo = new Promise<void>((listo) => {
    // Entró, la rechazaron o quedó trabada.
    const mirar = () => {
      if (!esa || buscar() !== esa) listo();
    };
    dejar = suscribirVentas(mirar);
    mirar();
    if (ms !== undefined) plazo = setTimeout(listo, ms);
  });
  // El que está en curso no repite las que ya probó: puede faltar otro.
  const recorridos = Promise.resolve(mio.recorrido).then(enviarPendientes);
  await Promise.race([seSupo, recorridos]);
  dejar();
  clearTimeout(plazo);
  if (mio.pedida === id) mio.pedida = null;
}

/** Envía una que falta enviar, antes que las demás, y espera a lo más ese plazo. */
export async function enviarEsta(id: string, ms = 3000): Promise<void> {
  if (abierto) await esperarPor(abierto, id, ms);
}

/**
 * «Probar otra vez» una no aceptada: vuelve a la cola con su identificador y sus datos. Con
 * «listo» ya se probó; con «fallo» no salió, porque el celular no pudo guardarlo.
 */
export async function probarOtraVez(id: string): Promise<'listo' | 'fallo'> {
  // Sin sesión no se ofrece: vuelve al entrar.
  const mio = conSesion();
  if (!mio) return 'fallo';
  const vuelve = await enFila(async () => {
    const { db } = await leerArchivo(mio);
    // Si ya está en el cuaderno, no puede entrar también a las cuentas.
    if (mio.cola.find((venta) => venta.id === id)?.anotada !== false) throw new Error('Anotada');
    // Primero el archivo: si entra y la app muere, no puede quedar como no aceptada.
    await db.runAsync('UPDATE cola SET rechazo = NULL WHERE id = ?', id);
    cambiarEnCola(mio, id, { rechazo: null });
    mio.pedida = id;
  });
  if (!vuelve) return 'fallo';
  await esperarPor(mio, id);
  return 'listo';
}

/** «Ya la anoté»: deja de avisar, pero la venta se queda. Una que falta enviar no se anota. */
export async function yaLaAnote(id: string): Promise<'listo' | 'fallo'> {
  const mio = abierto;
  if (!mio) return 'fallo';
  const guardada = await enFila(async () => {
    const { db } = await leerArchivo(mio);
    const rechazo = mio.cola.find((venta) => venta.id === id)?.rechazo;
    if (typeof rechazo !== 'string') throw new Error('Se está enviando');
    // El rechazo también: si no se pudo guardar en su momento, al abrir la app se enviaría otra vez.
    await db.runAsync(
      "UPDATE cola SET rechazo = ?, datos = json_set(datos, '$.anotada', json('true')) WHERE id = ?",
      rechazo,
      id,
    );
    cambiarEnCola(mio, id, { anotada: true });
  });
  return guardada ? 'listo' : 'fallo';
}

// ---------------------------------------------------------------- el archivo

let archivo: Archivo | null = null;
// Todo lo que toca el archivo pasa por aquí. Si falla, se sigue con lo que hay en memoria.
const enFila = crearFila();

/**
 * Las bodegas con ventas por enviar en este celular, o `null` si no se pudo leer todo. Nunca lanza.
 */
export async function bodegasPorEnviar(): Promise<string[] | null> {
  let bodegas: string[] | null = null;
  await enFila(async () => {
    archivo ??= await abrirArchivo();
    const filas = await archivo.db.getAllAsync<{ bodega: string }>(
      'SELECT DISTINCT bodega FROM cola WHERE rechazo IS NULL',
    );
    if (!archivo.ilegible) bodegas = filas.map(({ bodega }) => bodega);
  });
  return bodegas;
}

async function leer(mio: Abierto): Promise<void> {
  if (mio.entrega && !mio.leido) {
    // Fuera de la fila: si el almacén seguro tarda, el archivo no espera.
    const pases = await mio.entrega.leerPases();
    // Otra lectura pudo terminar antes.
    if (mio !== abierto || mio.leido) return;
    if (pases === 'hay_sesion') return publicar(mio, { ilegible: false });
    if (pases === 'no_se_pudo_leer') return publicar(mio, { ilegible: true });
    mio.entrega.pases = pases;
  }
  await enFila(async () => void (await leerArchivo(mio)));
}

/**
 * El archivo, con lo suyo ya en memoria. Si antes no se pudo leer, prueba otra vez. Solo se llama
 * desde la fila.
 */
async function leerArchivo(mio: Abierto): Promise<Archivo> {
  try {
    archivo ??= await abrirArchivo();
    if (mio.leido) return archivo;
    if (tieneSesion(mio)) await leerLoDeLaSesion(mio, archivo);
    else if (mio.entrega?.pases) {
      await leerParaEntregar(mio, mio.entrega.pases, mio.entrega.tokens, archivo);
    }
  } catch (error) {
    publicar(mio, { ilegible: true });
    throw error;
  }
  void enviarPendientes();
  return archivo;
}

type FilaDeCola = { datos: string } & Pick<EnCola, 'id' | 'rechazo'>;

/** Las que se entienden, de la más antigua a la más nueva. */
const entenderCola = (filas: FilaDeCola[]): EnCola[] =>
  filas
    .flatMap(({ id, datos, rechazo }) => {
      const venta = entender<Confirmada & Partial<Pick<EnCola, 'anotada' | 'enCuentas'>>>(datos);
      return venta
        ? [{ ...venta, id, rechazo, trabada: false, anotada: venta.anotada ?? false }]
        : [];
    })
    .sort((a, b) => a.hora - b.hora);

/**
 * Solo la cola: la venta a medias y la última, de la bodega que sean, ni se leen ni se borran. Van
 * primero las que tienen pase; las demás se cuentan, y esperan a que alguien entre.
 */
async function leerParaEntregar(
  mio: Abierto,
  pases: Pase[],
  tokens: Map<string, string>,
  { db, ilegible }: Archivo,
): Promise<void> {
  const filas = await db.getAllAsync<FilaDeCola & { bodega: string }>(
    'SELECT id, bodega, datos, rechazo FROM cola ORDER BY rowid',
  );
  // Si una bodega tiene varios pases vale el más nuevo, que va primero.
  const bodegas = [...new Set(pases.map(({ bodega }) => bodega))];
  const suyas = bodegas.map((bodega) => filas.filter((fila) => fila.bodega === bodega));
  suyas.forEach((ventas, i) => {
    const token = pases.find(({ bodega }) => bodega === bodegas[i])?.token;
    if (token) ventas.forEach(({ id }) => tokens.set(id, token));
  });
  const sinPase = filas.filter((fila) => !bodegas.includes(fila.bodega));
  mio.cola = [...suyas, sinPase].flatMap(entenderCola);
  mio.leido = true;
  publicar(mio, {
    ...colaQueSeVe(mio),
    ilegible: ilegible || mio.cola.length < filas.length,
  });
}

async function leerLoDeLaSesion(mio: ConSesion, { db, ilegible }: Archivo): Promise<void> {
  const bodega = mio.sesion.bodega.id;
  // Lo de otra bodega se borra. Si no se puede, igual no se muestra.
  for (const tabla of ['actual', 'ultima']) {
    await db.runAsync(`DELETE FROM ${tabla} WHERE bodega <> ?`, bodega).catch(() => {});
  }
  type Fila = { datos: string };
  const actual = await db.getFirstAsync<Fila>('SELECT datos FROM actual WHERE bodega = ?', bodega);
  const ultima = await db.getFirstAsync<Fila>('SELECT datos FROM ultima WHERE bodega = ?', bodega);
  const cola = await db.getAllAsync<FilaDeCola>(
    'SELECT id, datos, rechazo FROM cola WHERE bodega = ? ORDER BY rowid',
    bodega,
  );
  const deOtras = await db.getFirstAsync<{ cuantas: number }>(
    'SELECT count(*) AS cuantas FROM cola WHERE bodega <> ? AND rechazo IS NULL',
    bodega,
  );

  const sinGuardar = mio.actual.lineas.length > 0;
  mio.actual = juntar(entender<Actual>(actual?.datos) ?? NINGUNA, mio.actual);
  mio.cola = entenderCola(cola);
  mio.leido = true;
  let laUltima = leerJson<Ventas['ultima']>(ultima?.datos);
  if (laUltima?.id && mio.anuladas.has(laUltima.id)) {
    await escribirAnulada(db, mio, laUltima.id).catch(() => {});
    laUltima = { ...laUltima, anulada: true };
  }
  publicar(mio, {
    ...comoSeVe(mio),
    ...colaQueSeVe(mio),
    ultima: laUltima,
    ilegible: ilegible || mio.cola.length < cola.length,
    deOtras: deOtras?.cuantas ?? 0,
  });
  if (sinGuardar) guardarActual(mio);
}

function leerJson<T>(texto: string | undefined): T | null {
  try {
    return texto ? (JSON.parse(texto) as T) : null;
  } catch {
    return null;
  }
}

/** Una venta guardada, o `null` si no se entiende: una fila rota no deja sin vender al resto. */
function entender<T extends { lineas: Linea[] }>(datos: string | undefined): T | null {
  const venta = leerJson<Partial<T>>(datos);
  if (!Array.isArray(venta?.lineas)) return null;
  const lineas = venta.lineas.map(entenderLinea);
  return lineas.includes(null) ? null : ({ ...venta, lineas } as T);
}

/** Guarda la venta a medias como esté cuando le toque su turno. */
function guardarActual(mio: ConSesion) {
  void enFila(async () => {
    const { db } = await leerArchivo(mio);
    await escribirActual(db, mio.sesion.bodega.id, mio.confirmando?.venta ?? mio.actual);
  });
}

async function escribirActual(db: SQLiteDatabase, bodega: string, actual: Actual) {
  if (actual.lineas.length > 0) {
    await db.runAsync(
      'INSERT OR REPLACE INTO actual VALUES (?, ?)',
      bodega,
      JSON.stringify(actual),
    );
  } else {
    await db.runAsync('DELETE FROM actual WHERE bodega = ?', bodega);
  }
}
