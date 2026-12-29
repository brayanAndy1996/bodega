// Los productos y los clientes de la bodega: las dos listas viven en memoria y `catalogo.db` las
// conserva (valores.md de la 004, «Catálogo guardado», y de la 010, «En el celular»).
import {
  alNoDejarAnotar,
  bajarClientes,
  bajarProductos,
  type Cliente,
  type ListaClientes,
  type ListaProductos,
  type Producto,
  type Resultado,
  type SesionAbierta,
} from '@mi-bodega/cliente';
import { deleteDatabaseAsync, openDatabaseAsync, type SQLiteDatabase } from 'expo-sqlite';
import { AppState } from 'react-native';

import { direccionDelServidor } from '../conexion/direccion';
import {
  abrirFotos,
  borrarFotos,
  cerrarFotos,
  dejarSoloLasDe,
  haySenal,
} from '../fotos/guardadas';
import { crearFila } from './fila';

/** Horas del celular, en milisegundos. */
export type Conexion = {
  /** De cuándo son las dos listas que se ven. `null`: no se sabe. */
  lista: number | null;
  /** La última vez que el servidor contestó. */
  contacto: number;
  /** La hora más alta vista desde entonces: si el reloj retrocede, se nota. */
  visto: number;
};

export type Catalogo = {
  productos: Producto[];
  /** Ya se bajó entero alguna vez. */
  completo: boolean;
  /** Con la deuda que dice el servidor. La que se ve la entrega `useClientes`. */
  clientes: Cliente[];
  /** Los clientes ya se bajaron todos alguna vez. */
  clientesCompletos: boolean;
  bajando: boolean;
  /** El archivo estaba dañado y todavía no se ha vuelto a bajar todo. */
  perdido: boolean;
  /** Por qué no se pudo la última bajada. */
  fallo: Exclude<Resultado<unknown>, { estado: 'listo' }> | null;
  /** `null`: todavía no se sabe. */
  conexion: Conexion | null;
  /** Lo último que dijo el servidor: si es `true`, no se empieza una venta ni se anota nada. */
  soloVer: boolean;
};

type ConVersion = { id: string; version: number };
type Lista<T> = {
  porId: Map<string, T>;
  /** La `version` más alta que ya se bajó. */
  desde: number;
};
const listaVacia = <T>(): Lista<T> => ({ porId: new Map(), desde: 0 });

/** El catálogo de una sesión. Al salir o cambiar de cuenta se crea otro. */
type Abierto = {
  sesion: SesionAbierta;
  productos: Lista<Producto>;
  clientes: Lista<Cliente>;
  /** Termina cuando ya se leyó el archivo. */
  lectura: Promise<unknown>;
  bajada: Promise<void> | null;
  /** La bajada en curso está enviando la cola, que puede tardar minutos. */
  esperandoLaCola: boolean;
  /** Termina cuando esa bajada empieza a esperar. */
  empezoAEsperar: Promise<void>;
  /** La pregunta por «Solo ver» que va aparte de la bajada. */
  pregunta: Promise<void> | null;
  /** Cuántos pedidos salieron, y cuál es el más nuevo que ya dijo cada cosa. */
  pedidos: { salieron: number; conexion: number; soloVer: number };
  dejarDeSeguir: () => void;
};

const CADA_MS = 30_000;
const VACIO: Catalogo = {
  productos: [],
  completo: false,
  clientes: [],
  clientesCompletos: false,
  bajando: false,
  perdido: false,
  fallo: null,
  conexion: null,
  soloVer: false,
};

let visto = VACIO;
// Todo lo que llega tarde compara el suyo con este: si ya es otro, se descarta.
let abierto: Abierto | null = null;
const suscritos = new Set<() => void>();
let antesDeVerse = () => Promise.resolve();

export const verCatalogo = (): Catalogo => visto;

export function suscribirCatalogo(avisar: () => void): () => void {
  suscritos.add(avisar);
  return () => {
    suscritos.delete(avisar);
  };
}

/** Qué hacer con cada bajada que sale bien. Se ve cuando termina, menos la primera lista. */
export function antesDeCadaBajada(hacer: () => Promise<void>) {
  antesDeVerse = hacer;
}

function publicar(cambios: Partial<Catalogo>) {
  visto = { ...visto, ...cambios };
  suscritos.forEach((avisar) => avisar());
}

/**
 * Lee lo guardado, baja lo que cambió y sigue cada 30 segundos y al volver a la app. La lista no
 * sale hasta que termine `antes`.
 */
export function abrirCatalogo(
  sesion: SesionAbierta,
  antes: Promise<unknown> = Promise.resolve(),
): Promise<void> {
  if (abierto?.sesion.token !== sesion.token) {
    cerrarCatalogo();
    const mio: Abierto = {
      sesion,
      productos: listaVacia(),
      clientes: listaVacia(),
      lectura: Promise.resolve(),
      bajada: null,
      esperandoLaCola: false,
      empezoAEsperar: Promise.resolve(),
      pregunta: null,
      pedidos: { salieron: 0, conexion: 0, soloVer: 0 },
      dejarDeSeguir: () => {},
    };
    abierto = mio;
    abrirFotos(sesion);
    mio.lectura = leerLoGuardado(mio, antes);
    mio.dejarDeSeguir = seguir(mio);
  }
  return actualizarCatalogo();
}

/**
 * Baja lo que cambió, o espera a la bajada que ya está en curso. Si esa está enviando la cola, pregunta
 * aparte por «Solo ver». En «Solo ver» termina al saber si sigue, sin esperar a la cola. Nunca lanza.
 */
export function actualizarCatalogo(): Promise<void> {
  const mio = abierto;
  if (!mio) return Promise.resolve();
  const { soloVer } = visto;
  const respuesta = mio.esperandoLaCola ? preguntarSoloVer(mio) : null;
  const bajada = bajarOEsperar(mio);
  return soloVer ? (respuesta ?? Promise.race([mio.empezoAEsperar, bajada])) : bajada;
}

function bajarOEsperar(mio: Abierto): Promise<void> {
  mio.bajada ??= bajar(mio).finally(() => {
    mio.bajada = null;
  });
  return mio.bajada;
}

/** Una a la vez. Los productos que traiga no se miran: los pone la bajada, después de la cola. */
function preguntarSoloVer(mio: Abierto): Promise<void> {
  mio.pregunta ??= mio.lectura
    .then(() => pedirPagina(mio, bajarProductos, mio.productos.desde))
    .then(() => {})
    .finally(() => {
      mio.pregunta = null;
    });
  return mio.pregunta;
}

// La lista dice si está en «Solo ver»: se pide sin esperar a los 30 segundos. Lo que ya venía en
// camino pudo salir antes de vencer.
alNoDejarAnotar(() => {
  const mio = abierto;
  if (!mio?.bajada) return void actualizarCatalogo();
  const enCamino = mio.pregunta;
  void preguntarSoloVer(mio);
  void enCamino?.then(() => {
    if (mio === abierto && !visto.soloVer) void preguntarSoloVer(mio);
  });
});

/** Lo que devolvió un `PUT`. Termina cuando está en el celular, sin esperar a la bajada. */
export async function guardarEnCatalogo(token: string, ...productos: Producto[]): Promise<void> {
  const mio = abierto;
  if (mio?.sesion.token !== token) return;
  publicar({ productos: juntar(mio.productos, productos, visto.productos) });
  const escritura = escribir(mio, 'productos', productos);
  // Sin preguntar aparte: cada venta de la cola pasa por aquí.
  void bajarOEsperar(mio);
  await escritura;
}

/** Los clientes que devolvió el servidor. Se ven enseguida; termina cuando están en el celular. */
export async function guardarClientes(token: string, ...clientes: Cliente[]): Promise<void> {
  const mio = abierto;
  if (mio?.sesion.token !== token) return;
  const suyos = conLoCorregido(mio.clientes, clientes);
  publicar({ clientes: juntar(mio.clientes, suyos, visto.clientes) });
  await escribir(mio, 'clientes', suyos);
}

/**
 * El nombre y el celular corregidos, con la deuda y la `version` que ya tenía: así entra después la
 * copia que sí trae su deuda. Solo en memoria: si la app muere, los trae la bajada.
 */
export function mostrarCorregido(token: string, cliente: Cliente): void {
  const mio = abierto;
  if (mio?.sesion.token !== token) return;
  const { porId } = mio.clientes;
  const habia = porId.get(cliente.id);
  if (!habia || cliente.edicion <= habia.edicion) return;
  const { deuda, ultima_vez, version } = habia;
  porId.set(cliente.id, { ...cliente, deuda, ultima_vez, version });
  publicar({ clientes: [...porId.values()] });
}

/** El servidor cerró esa sesión: se borra el catálogo y la pantalla a la vista va al ingreso. */
export async function perderSesion(token: string, fallo: Catalogo['fallo']): Promise<void> {
  if (abierto?.sesion.token !== token) return;
  cerrar(fallo);
  await borrarDelCelular();
}

/** Deja de bajar y olvida la lista y las fotos; los archivos quedan. */
export function cerrarCatalogo(): void {
  cerrar(null);
  void enFila(cerrarArchivo);
}

/** Al salir y con `sesion_cerrada`. Nunca lanza: si el archivo no se puede borrar, se sale igual. */
export async function borrarCatalogo(): Promise<void> {
  cerrar(null);
  await borrarDelCelular();
}

const borrarDelCelular = () => Promise.all([enFila(borrarArchivo), borrarFotos()]);

function cerrar(fallo: Catalogo['fallo']) {
  abierto?.dejarDeSeguir();
  abierto = null;
  cerrarFotos();
  publicar({ ...VACIO, fallo });
}

function seguir(mio: Abierto): () => void {
  const actualizar = () => void actualizarCatalogo();
  let reloj = setInterval(actualizar, CADA_MS);
  const oyente = AppState.addEventListener('change', (estado) => {
    clearInterval(reloj);
    if (estado !== 'active' || mio !== abierto) return;
    reloj = setInterval(actualizar, CADA_MS);
    actualizar();
  });
  return () => {
    clearInterval(reloj);
    oyente.remove();
  };
}

/**
 * Pide una página y anota lo que dice de la conexión y de «Solo ver», si no lo dijo ya un pedido más
 * nuevo. `null`: falló, o ya es otra sesión. `sigue`: la misma bajada ya tuvo respuesta, y otra igual no
 * dice nada nuevo de la conexión.
 */
async function pedirPagina<T extends { hay_mas: boolean; solo_ver?: boolean }>(
  mio: Abierto,
  pagina: (url: string, token: string, desde?: number) => Promise<Resultado<T>>,
  desde: number,
  sigue = false,
): Promise<T | null> {
  if (mio !== abierto) return null;
  const { token } = mio.sesion;
  const { pedidos } = mio;
  const este = (pedidos.salieron += 1);
  const resultado = await pagina(direccionDelServidor(), token, desde);
  if (mio !== abierto) return null;
  if (resultado.estado === 'rechazado' && resultado.codigo === 'sesion_cerrada') {
    await perderSesion(token, resultado);
    return null;
  }
  const cambios: Partial<Catalogo> = {};
  const datos = resultado.estado === 'listo' ? resultado.datos : null;
  if (este > pedidos.conexion) {
    pedidos.conexion = este;
    if (!sigue || visto.fallo || resultado.estado !== 'listo') {
      const contesto = resultado.estado !== 'sin_conexion';
      cambios.fallo = resultado.estado === 'listo' ? null : resultado;
      cambios.conexion = trasIntentar(contesto);
      haySenal(contesto);
      void guardarConexion(mio, cambios.conexion);
    }
  }
  if (datos?.solo_ver !== undefined && este > pedidos.soloVer) {
    pedidos.soloVer = este;
    cambios.soloVer = datos.solo_ver;
    // Cada vez: si el celular estaba lleno, se guarda en cuanto haya lugar.
    void guardarSoloVer(mio, datos.solo_ver);
  }
  // Antes de `antesDeVerse`, que con muchas ventas por enviar tarda minutos.
  const cambia = cambios.conexion || (cambios.soloVer ?? visto.soloVer) !== visto.soloVer;
  if (cambia) publicar(cambios);
  return datos;
}

/** Primero los productos y luego los clientes: si estos fallan, igual se puede vender. */
async function bajar(mio: Abierto): Promise<void> {
  publicar({ bajando: true });
  let empezo = () => {};
  mio.empezoAEsperar = new Promise((listo) => {
    empezo = listo;
  });
  await mio.lectura;
  const esperarLaCola: Espera = async (cola) => {
    mio.esperandoLaCola = true;
    empezo();
    await cola.finally(() => {
      mio.esperandoLaCola = false;
    });
  };
  let contesto = false;
  async function pedir<T extends { hay_mas: boolean; solo_ver?: boolean }>(
    pagina: (url: string, token: string, desde?: number) => Promise<Resultado<T>>,
    desde: number,
  ): Promise<T | null> {
    const datos = await pedirPagina(mio, pagina, desde, contesto);
    contesto = true;
    if (!datos && mio === abierto) publicar({ bajando: false });
    return datos;
  }

  const productos = await bajarTodosLosProductos(
    mio,
    (desde) => pedir(bajarProductos, desde),
    esperarLaCola,
  );
  if (productos === 'corte') return;
  if (productos === 'entera') dejarSoloLasDe(() => visto.productos);
  const clientes = await bajarTodosLosClientes(
    mio,
    (desde) => pedir(bajarClientes, desde),
    esperarLaCola,
  );
  if (clientes === 'corte') return;
  if (productos === 'a_medias' || clientes === 'a_medias') return publicar({ bajando: false });
  const conexion = { ...(visto.conexion ?? trasIntentar(true)), lista: Date.now() };
  publicar({ bajando: false, conexion });
  void guardarConexion(mio, conexion);
}

type Pagina<T> = (desde: number) => Promise<T | null>;
type Espera = (cola: Promise<void>) => Promise<void>;
/**
 * `a_medias`: el servidor dice que hay más pero no avanza; se deja para la próxima, sin pedir sin
 * parar. `corte`: falló, o ya es otra sesión.
 */
type Quedo = 'entera' | 'a_medias' | 'corte';

async function bajarTodosLosProductos(
  mio: Abierto,
  pedir: Pagina<ListaProductos>,
  esperar: Espera,
): Promise<Quedo> {
  const lista = mio.productos;
  for (;;) {
    const { desde } = lista;
    const pagina = await pedir(desde);
    if (!pagina) return 'corte';
    const antesDeEsta = antesDeVerse();
    // Sin la primera lista no hay qué vender: esa no espera.
    if (visto.completo) await esperar(antesDeEsta);
    if (mio !== abierto) return 'corte';
    const { productos, hay_mas } = pagina;
    const hasta = productos.at(-1)?.version ?? desde;
    lista.desde = hasta;
    const antes = visto.completo;
    const completo = antes || !hay_mas;
    publicar({
      productos: juntar(lista, productos, visto.productos),
      completo,
      perdido: visto.perdido && !completo,
    });
    if (productos.length > 0 || completo !== antes) {
      await escribir(mio, 'productos', productos, { desde, hasta, completo });
    }
    if (!hay_mas) return 'entera';
    if (hasta <= desde) return 'a_medias';
  }
}

async function bajarTodosLosClientes(
  mio: Abierto,
  pedir: Pagina<ListaClientes>,
  esperar: Espera,
): Promise<Quedo> {
  const lista = mio.clientes;
  for (;;) {
    const { desde } = lista;
    const pagina = await pedir(desde);
    if (!pagina) return 'corte';
    const { hay_mas } = pagina;
    // Pudo fiarse algo mientras bajaba. La primera lista no espera, y una página vacía no cambia
    // ninguna deuda: los productos ya movieron la cola en esta bajada.
    if (visto.clientesCompletos && pagina.clientes.length > 0) {
      await esperar(antesDeVerse());
    }
    if (mio !== abierto) return 'corte';
    const clientes = conLoCorregido(lista, pagina.clientes);
    const hasta = clientes.at(-1)?.version ?? desde;
    lista.desde = hasta;
    const antes = visto.clientesCompletos;
    const completo = antes || !hay_mas;
    publicar({
      clientes: juntar(lista, clientes, visto.clientes),
      clientesCompletos: completo,
    });
    if (clientes.length > 0 || completo !== antes) {
      await escribir(mio, 'clientes', clientes, { desde, hasta, completo });
    }
    if (!hay_mas) return 'entera';
    if (hasta <= desde) return 'a_medias';
  }
}

/** Las horas de la conexión después de un pedido. */
function trasIntentar(contesto: boolean): Conexion {
  const ahora = Date.now();
  const antes = visto.conexion;
  return contesto || !antes
    ? { lista: antes?.lista ?? null, contacto: ahora, visto: ahora }
    : { ...antes, visto: Math.max(antes.visto, ahora) };
}

/** El servidor contestó a una venta. Solo importa si la lista no baja: si no, ya lo anota ella. */
export function anotarContacto(token: string): void {
  const mio = abierto;
  if (mio?.sesion.token !== token || visto.fallo?.estado !== 'sin_conexion') return;
  const conexion = trasIntentar(true);
  publicar({ conexion });
  void guardarConexion(mio, conexion);
}

/** Una copia de antes de una corrección trae su deuda, y el nombre que ya se corrigió no vuelve. */
const conLoCorregido = ({ porId }: Lista<Cliente>, clientes: Cliente[]): Cliente[] =>
  clientes.map((nuevo) => {
    const habia = porId.get(nuevo.id);
    if (!habia || habia.edicion <= nuevo.edicion) return nuevo;
    const { nombre, celular, edicion } = habia;
    return { ...nuevo, nombre, celular, edicion };
  });

/** De dos copias queda la de mayor `version`. Si nada cambia, devuelve la misma lista. */
function juntar<T extends ConVersion>({ porId }: Lista<T>, nuevos: T[], habia: T[]): T[] {
  const mejores = nuevos.filter((n) => n.version > (porId.get(n.id)?.version ?? -1));
  for (const nuevo of mejores) porId.set(nuevo.id, nuevo);
  return mejores.length > 0 ? [...porId.values()] : habia;
}

// ---------------------------------------------------------------- el archivo

const ARCHIVO = 'catalogo.db';
const TABLAS = `
  CREATE TABLE IF NOT EXISTS estado (bodega TEXT NOT NULL, desde INTEGER NOT NULL, completo INTEGER NOT NULL);
  CREATE TABLE IF NOT EXISTS productos (id TEXT PRIMARY KEY, version INTEGER NOT NULL, datos TEXT NOT NULL);
`;
const TABLA_CONEXION = `
  CREATE TABLE IF NOT EXISTS conexion (bodega TEXT PRIMARY KEY, lista INTEGER, contacto INTEGER NOT NULL, visto INTEGER NOT NULL)
`;
const TABLA_SOLO_VER = `
  CREATE TABLE IF NOT EXISTS solo_ver (bodega TEXT PRIMARY KEY, solo_ver INTEGER NOT NULL)
`;
const TABLAS_DE_CLIENTES = `
  CREATE TABLE IF NOT EXISTS clientes (id TEXT PRIMARY KEY, version INTEGER NOT NULL, datos TEXT NOT NULL);
  CREATE TABLE IF NOT EXISTS estado_clientes (bodega TEXT PRIMARY KEY, desde INTEGER NOT NULL, completo INTEGER NOT NULL);
`;
const SIN_CLIENTES = 'DELETE FROM clientes; DELETE FROM estado_clientes';
/** Dónde está cada lista y hasta dónde llegó. */
const ESTADO_DE = { productos: 'estado', clientes: 'estado_clientes' } as const;
type Estado = { bodega: string; desde: number; completo: number };

let base: SQLiteDatabase | null = null;
// Todo lo que toca el archivo pasa por aquí. Si falla, se sigue con la lista en memoria.
const enFila = crearFila();

function leerLoGuardado(mio: Abierto, antes: Promise<unknown>): Promise<unknown> {
  return enFila(async () => {
    await antes;
    if (mio !== abierto) return;
    let perdido = false;
    try {
      const guardado = await leerArchivo(mio.sesion.bodega.id).catch(async () => {
        // Dañado: se rehace vacío y se baja todo.
        perdido = true;
        await borrarArchivo().catch(() => {});
        return leerArchivo(mio.sesion.bodega.id);
      });
      if (mio !== abierto) return;
      const { productos, completo, conexion, soloVer, losClientes } = guardado;
      mio.productos.desde = guardado.desde;
      mio.clientes.desde = losClientes.desde;
      publicar({
        productos: juntar(mio.productos, productos, visto.productos),
        completo,
        clientes: juntar(mio.clientes, losClientes.clientes, visto.clientes),
        clientesCompletos: losClientes.completo,
        conexion,
        soloVer,
      });
    } finally {
      if (perdido && mio === abierto) publicar({ perdido });
    }
  });
}

/** Lo borrado o cambiado se sobrescribe: ningún nombre queda en un rincón del archivo. */
async function abrirArchivo(): Promise<SQLiteDatabase> {
  const db = (base ??= await openDatabaseAsync(ARCHIVO));
  await db.execAsync('PRAGMA secure_delete = ON');
  return db;
}

async function leerArchivo(bodega: string) {
  const db = await abrirArchivo();
  await db.execAsync(TABLAS);
  // Aparte: si el disco está lleno y no se puede crear, la lista que ya había sigue sirviendo.
  await db.execAsync(TABLA_CONEXION).catch(() => {});
  await db.execAsync(TABLA_SOLO_VER).catch(() => {});
  const hayDeClientes = await db.execAsync(TABLAS_DE_CLIENTES).then(
    () => true,
    () => false,
  );
  const estado = await db.getFirstAsync<Estado>('SELECT * FROM estado');
  if (estado?.bodega !== bodega) {
    await db.withTransactionAsync(async () => {
      await db.execAsync('DELETE FROM productos; DELETE FROM estado; DELETE FROM conexion');
      if (hayDeClientes) await db.execAsync(SIN_CLIENTES);
      await db.runAsync('INSERT INTO estado VALUES (?, 0, 0)', bodega);
    });
    // Aparte: si la tabla no se pudo crear, no hay qué borrar.
    await db.runAsync('DELETE FROM solo_ver').catch(() => {});
  }
  const losClientes = hayDeClientes ? await leerClientes(db, bodega) : NINGUNO;
  if (estado?.bodega !== bodega) {
    return { desde: 0, completo: false, productos: [], conexion: null, soloVer: false, losClientes };
  }
  const filas = await db.getAllAsync<{ datos: string }>('SELECT datos FROM productos');
  const productos = filas.map(({ datos }) => JSON.parse(datos) as Producto);
  // Lo guardó la app anterior, sin stock: vale como dañado.
  if (productos.some((p) => p.stock === undefined || p.contado === undefined)) {
    throw new Error('Catálogo del formato anterior');
  }
  const conexion = await db
    .getFirstAsync<Conexion>(
      'SELECT lista, contacto, visto FROM conexion WHERE bodega = ?',
      bodega,
    )
    .catch(() => null);
  const soloVer = await db
    .getFirstAsync<{ solo_ver: number }>(
      'SELECT solo_ver FROM solo_ver WHERE bodega = ?',
      bodega,
    )
    .catch(() => null);
  return {
    desde: estado.desde,
    completo: estado.completo === 1,
    productos,
    conexion,
    soloVer: soloVer?.solo_ver === 1,
    losClientes,
  };
}

const NINGUNO = { desde: 0, completo: false, clientes: [] as Cliente[] };

/** Sin su fila en `estado_clientes` se empieza de cero. Si no se puede anotar, quedan en memoria. */
async function leerClientes(db: SQLiteDatabase, bodega: string): Promise<typeof NINGUNO> {
  const estado = await db.getFirstAsync<Estado>(
    'SELECT * FROM estado_clientes WHERE bodega = ?',
    bodega,
  );
  if (!estado) {
    await db
      .withTransactionAsync(async () => {
        await db.execAsync(SIN_CLIENTES);
        await db.runAsync('INSERT INTO estado_clientes VALUES (?, 0, 0)', bodega);
      })
      .catch(() => {});
    return NINGUNO;
  }
  const filas = await db.getAllAsync<{ datos: string }>('SELECT datos FROM clientes');
  return {
    desde: estado.desde,
    completo: estado.completo === 1,
    clientes: filas.map(({ datos }) => JSON.parse(datos) as Cliente),
  };
}

function guardarConexion(mio: Abierto, { lista, contacto, visto: hora }: Conexion) {
  return enFila(async () => {
    if (mio !== abierto) return;
    await base?.runAsync(
      'INSERT OR REPLACE INTO conexion VALUES (?, ?, ?, ?)',
      mio.sesion.bodega.id,
      lista,
      contacto,
      hora,
    );
  });
}

function guardarSoloVer(mio: Abierto, soloVer: boolean) {
  return enFila(async () => {
    if (mio !== abierto) return;
    await base?.runAsync(
      'INSERT OR REPLACE INTO solo_ver VALUES (?, ?)',
      mio.sesion.bodega.id,
      soloVer ? 1 : 0,
    );
  });
}

/** Los productos o los clientes y, si son de una bajada, hasta dónde llegó: todo o nada. */
function escribir(
  mio: Abierto,
  tabla: keyof typeof ESTADO_DE,
  nuevos: ConVersion[],
  avance?: { desde: number; hasta: number; completo: boolean },
): Promise<unknown> {
  return enFila(async () => {
    const db = base;
    if (mio !== abierto || !db) return;
    await db.withTransactionAsync(async () => {
      const estado = await db.getFirstAsync<Estado>('SELECT * FROM estado');
      if (estado?.bodega !== mio.sesion.bodega.id) return;
      await db.runAsync(
        `INSERT INTO ${tabla}
         SELECT json_extract(value, '$.id'), json_extract(value, '$.version'), value
         FROM json_each(?) WHERE true
         ON CONFLICT (id) DO UPDATE SET version = excluded.version, datos = excluded.datos
         WHERE excluded.version > ${tabla}.version`,
        JSON.stringify(nuevos),
      );
      if (!avance) return;
      // Si una página anterior no se pudo escribir, `desde` no la salta: se volverá a pedir.
      await db.runAsync(
        `UPDATE ${ESTADO_DE[tabla]} SET desde = ?, completo = ? WHERE desde = ?`,
        avance.hasta,
        avance.completo ? 1 : 0,
        avance.desde,
      );
    });
  });
}

async function cerrarArchivo(): Promise<void> {
  const db = base;
  // Antes de cerrar: si falla, la próxima vez se abre de nuevo.
  base = null;
  await db?.closeAsync();
}

/** `expo-sqlite` no borra un archivo abierto. */
async function borrarArchivo(): Promise<void> {
  try {
    await cerrarArchivo();
    await deleteDatabaseAsync(ARCHIVO);
  } catch {
    // Si no se deja borrar, que no quede nadie en él.
    try {
      await (await abrirArchivo()).execAsync(SIN_CLIENTES);
    } finally {
      await cerrarArchivo();
    }
  }
}
