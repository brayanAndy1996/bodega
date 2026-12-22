// Los productos de la bodega: la lista vive en memoria y `catalogo.db` la conserva
// (valores.md, «Catálogo guardado»).
import {
  bajarProductos,
  type Producto,
  type Resultado,
  type SesionAbierta,
} from '@mi-bodega/cliente';
import { deleteDatabaseAsync, openDatabaseAsync, type SQLiteDatabase } from 'expo-sqlite';
import { AppState } from 'react-native';

import { direccionDelServidor } from '../conexion/direccion';
import { crearFila } from './fila';

/** Horas del celular, en milisegundos. */
export type Conexion = {
  /** De cuándo es la lista que se ve. `null`: no se sabe. */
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
  bajando: boolean;
  /** El archivo estaba dañado y todavía no se ha vuelto a bajar todo. */
  perdido: boolean;
  /** Por qué no se pudo la última bajada. */
  fallo: Exclude<Resultado<unknown>, { estado: 'listo' }> | null;
  /** `null`: todavía no se sabe. */
  conexion: Conexion | null;
};

/** El catálogo de una sesión. Al salir o cambiar de cuenta se crea otro. */
type Abierto = {
  sesion: SesionAbierta;
  porId: Map<string, Producto>;
  /** La `version` más alta que ya se bajó. */
  desde: number;
  /** Termina cuando ya se leyó el archivo. */
  lectura: Promise<unknown>;
  bajada: Promise<void> | null;
  dejarDeSeguir: () => void;
};

const CADA_MS = 30_000;
const VACIO: Catalogo = {
  productos: [],
  completo: false,
  bajando: false,
  perdido: false,
  fallo: null,
  conexion: null,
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
      porId: new Map(),
      desde: 0,
      lectura: Promise.resolve(),
      bajada: null,
      dejarDeSeguir: () => {},
    };
    abierto = mio;
    mio.lectura = leerLoGuardado(mio, antes);
    mio.dejarDeSeguir = seguir(mio);
  }
  return actualizarCatalogo();
}

/** Baja lo que cambió, o espera a la bajada que ya está en curso. Nunca lanza. */
export function actualizarCatalogo(): Promise<void> {
  const mio = abierto;
  if (!mio) return Promise.resolve();
  mio.bajada ??= bajar(mio).finally(() => {
    mio.bajada = null;
  });
  return mio.bajada;
}

/** Lo que devolvió un `PUT`. Termina cuando está en el celular, sin esperar a la bajada. */
export async function guardarEnCatalogo(token: string, ...productos: Producto[]): Promise<void> {
  const mio = abierto;
  if (mio?.sesion.token !== token) return;
  publicar({ productos: juntar(mio, productos) });
  const escritura = escribir(mio, productos);
  void actualizarCatalogo();
  await escritura;
}

/** El servidor cerró esa sesión: se borra el catálogo y la pantalla a la vista va al ingreso. */
export async function perderSesion(token: string, fallo: Catalogo['fallo']): Promise<void> {
  if (abierto?.sesion.token !== token) return;
  cerrar(fallo);
  await enFila(borrarArchivo);
}

/** Deja de bajar y olvida la lista; el archivo queda. */
export function cerrarCatalogo(): void {
  cerrar(null);
  void enFila(cerrarArchivo);
}

/** Al salir y con `sesion_cerrada`. Nunca lanza: si el archivo no se puede borrar, se sale igual. */
export async function borrarCatalogo(): Promise<void> {
  cerrar(null);
  await enFila(borrarArchivo);
}

function cerrar(fallo: Catalogo['fallo']) {
  abierto?.dejarDeSeguir();
  abierto = null;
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

async function bajar(mio: Abierto): Promise<void> {
  publicar({ bajando: true });
  await mio.lectura;
  let sigue = true;
  /** `null` hasta la primera respuesta de esta bajada. */
  let conexion: Conexion | null = null;
  while (sigue && mio === abierto) {
    const desde = mio.desde;
    const resultado = await bajarProductos(direccionDelServidor(), mio.sesion.token, desde);
    if (mio !== abierto) return;
    if (resultado.estado !== 'listo') {
      if (resultado.estado === 'rechazado' && resultado.codigo === 'sesion_cerrada') {
        await perderSesion(mio.sesion.token, resultado);
      } else {
        conexion = trasIntentar(resultado.estado === 'rechazado');
        publicar({ bajando: false, fallo: resultado, conexion });
        void guardarConexion(mio, conexion);
      }
      return;
    }
    if (!conexion) {
      // Antes de `antesDeVerse`, que con muchas ventas por enviar tarda minutos.
      conexion = trasIntentar(true);
      publicar({ fallo: null, conexion });
      void guardarConexion(mio, conexion);
    }
    const antesDeEsta = antesDeVerse();
    // Sin la primera lista no hay qué vender: esa no espera.
    if (visto.completo) await antesDeEsta;
    if (mio !== abierto) return;
    const { productos, hay_mas } = resultado.datos;
    const hasta = productos.at(-1)?.version ?? desde;
    // Si dice que hay más pero no avanza, se deja para la próxima: no se pide sin parar.
    sigue = hay_mas && hasta > desde;
    mio.desde = hasta;
    const antes = visto.completo;
    const completo = antes || !hay_mas;
    if (!hay_mas) conexion = { ...conexion, lista: Date.now() };
    publicar({
      productos: juntar(mio, productos),
      completo,
      bajando: sigue,
      perdido: visto.perdido && !completo,
      conexion,
    });
    if (productos.length > 0 || completo !== antes) {
      await escribir(mio, productos, { desde, hasta, completo });
    }
    if (!hay_mas) void guardarConexion(mio, conexion);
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

/** De dos copias queda la de mayor `version`. Si nada cambia, devuelve la misma lista. */
function juntar(mio: Abierto, nuevos: Producto[]): Producto[] {
  const mejores = nuevos.filter((p) => p.version > (mio.porId.get(p.id)?.version ?? -1));
  for (const producto of mejores) mio.porId.set(producto.id, producto);
  return mejores.length > 0 ? [...mio.porId.values()] : visto.productos;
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
      mio.desde = guardado.desde;
      const { productos, completo, conexion } = guardado;
      publicar({ productos: juntar(mio, productos), completo, conexion });
    } finally {
      if (perdido && mio === abierto) publicar({ perdido });
    }
  });
}

async function leerArchivo(bodega: string) {
  const db = (base ??= await openDatabaseAsync(ARCHIVO));
  await db.execAsync(TABLAS);
  // Aparte: si el disco está lleno y no se puede crear, la lista que ya había sigue sirviendo.
  await db.execAsync(TABLA_CONEXION).catch(() => {});
  const estado = await db.getFirstAsync<Estado>('SELECT * FROM estado');
  if (estado?.bodega !== bodega) {
    await db.withTransactionAsync(async () => {
      await db.execAsync('DELETE FROM productos; DELETE FROM estado; DELETE FROM conexion');
      await db.runAsync('INSERT INTO estado VALUES (?, 0, 0)', bodega);
    });
    return { desde: 0, completo: false, productos: [], conexion: null };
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
  return { desde: estado.desde, completo: estado.completo === 1, productos, conexion };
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

/** Los productos y, si vienen de una bajada, hasta dónde llegó: todo o nada. */
function escribir(
  mio: Abierto,
  productos: Producto[],
  avance?: { desde: number; hasta: number; completo: boolean },
): Promise<unknown> {
  return enFila(async () => {
    const db = base;
    if (mio !== abierto || !db) return;
    await db.withTransactionAsync(async () => {
      const estado = await db.getFirstAsync<Estado>('SELECT * FROM estado');
      if (estado?.bodega !== mio.sesion.bodega.id) return;
      await db.runAsync(
        `INSERT INTO productos
         SELECT json_extract(value, '$.id'), json_extract(value, '$.version'), value
         FROM json_each(?) WHERE true
         ON CONFLICT (id) DO UPDATE SET version = excluded.version, datos = excluded.datos
         WHERE excluded.version > productos.version`,
        JSON.stringify(productos),
      );
      if (!avance) return;
      // Si una página anterior no se pudo escribir, `desde` no la salta: se volverá a pedir.
      await db.runAsync(
        'UPDATE estado SET desde = ?, completo = ? WHERE desde = ?',
        avance.hasta,
        avance.completo ? 1 : 0,
        avance.desde,
      );
    });
  });
}

async function cerrarArchivo(): Promise<void> {
  await base?.closeAsync();
  base = null;
}

/** `expo-sqlite` no borra un archivo abierto. */
async function borrarArchivo(): Promise<void> {
  await cerrarArchivo();
  await deleteDatabaseAsync(ARCHIVO);
}
