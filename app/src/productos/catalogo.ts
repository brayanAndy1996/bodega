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

export type Catalogo = {
  productos: Producto[];
  /** Ya se bajó entero alguna vez. */
  completo: boolean;
  bajando: boolean;
  /** El archivo estaba dañado y todavía no se ha vuelto a bajar todo. */
  perdido: boolean;
  /** Por qué no se pudo la última bajada. */
  fallo: Exclude<Resultado<unknown>, { estado: 'listo' }> | null;
};

/** El catálogo de una sesión. Al salir o cambiar de cuenta se crea otro. */
type Abierto = {
  sesion: SesionAbierta;
  porId: Map<string, Producto>;
  /** La `version` más alta que ya se bajó. */
  desde: number;
  /** Termina cuando ya se leyó el archivo. */
  lectura: Promise<void>;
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
};

let visto = VACIO;
// Todo lo que llega tarde compara el suyo con este: si ya es otro, se descarta.
let abierto: Abierto | null = null;
const suscritos = new Set<() => void>();

export const verCatalogo = (): Catalogo => visto;

export function suscribirCatalogo(avisar: () => void): () => void {
  suscritos.add(avisar);
  return () => {
    suscritos.delete(avisar);
  };
}

function publicar(cambios: Partial<Catalogo>) {
  visto = { ...visto, ...cambios };
  suscritos.forEach((avisar) => avisar());
}

/** Lee lo guardado, baja lo que cambió y sigue cada 30 segundos y al volver a la app. */
export function abrirCatalogo(sesion: SesionAbierta): Promise<void> {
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
    mio.lectura = leerLoGuardado(mio);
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
export async function guardarEnCatalogo(token: string, producto: Producto): Promise<void> {
  const mio = abierto;
  if (mio?.sesion.token !== token) return;
  publicar({ productos: juntar(mio, [producto]) });
  const escritura = escribir(mio, [producto]);
  void actualizarCatalogo();
  await escritura;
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
  while (sigue && mio === abierto) {
    const desde = mio.desde;
    const resultado = await bajarProductos(direccionDelServidor(), mio.sesion.token, desde);
    if (mio !== abierto) return;
    if (resultado.estado !== 'listo') {
      if (resultado.estado === 'rechazado' && resultado.codigo === 'sesion_cerrada') {
        cerrar(resultado);
        await enFila(borrarArchivo);
      } else {
        publicar({ bajando: false, fallo: resultado });
      }
      return;
    }
    const { productos, hay_mas } = resultado.datos;
    const hasta = productos.at(-1)?.version ?? desde;
    // Si dice que hay más pero no avanza, se deja para la próxima: no se pide sin parar.
    sigue = hay_mas && hasta > desde;
    mio.desde = hasta;
    const antes = visto.completo;
    const completo = antes || !hay_mas;
    publicar({
      productos: juntar(mio, productos),
      completo,
      bajando: sigue,
      perdido: visto.perdido && !completo,
      fallo: null,
    });
    if (productos.length > 0 || completo !== antes) {
      await escribir(mio, productos, { desde, hasta, completo });
    }
  }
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
type Estado = { bodega: string; desde: number; completo: number };

let base: SQLiteDatabase | null = null;
let fila: Promise<unknown> = Promise.resolve();

/**
 * Todo lo que toca el archivo pasa por aquí, de a uno: `withTransactionAsync` no aparta lo que
 * otra escritura haga a la vez. Si falla, se sigue con la lista en memoria.
 */
function enFila(tarea: () => Promise<void>): Promise<void> {
  const turno = fila.then(tarea).catch(() => {});
  fila = turno;
  return turno;
}

function leerLoGuardado(mio: Abierto): Promise<void> {
  return enFila(async () => {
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
      publicar({ productos: juntar(mio, guardado.productos), completo: guardado.completo });
    } finally {
      if (perdido && mio === abierto) publicar({ perdido });
    }
  });
}

async function leerArchivo(bodega: string) {
  const db = (base ??= await openDatabaseAsync(ARCHIVO));
  await db.execAsync(TABLAS);
  const estado = await db.getFirstAsync<Estado>('SELECT * FROM estado');
  if (estado?.bodega !== bodega) {
    await db.withTransactionAsync(async () => {
      await db.execAsync('DELETE FROM productos; DELETE FROM estado');
      await db.runAsync('INSERT INTO estado VALUES (?, 0, 0)', bodega);
    });
    return { desde: 0, completo: false, productos: [] };
  }
  const filas = await db.getAllAsync<{ datos: string }>('SELECT datos FROM productos');
  const productos = filas.map(({ datos }) => JSON.parse(datos) as Producto);
  // Lo guardó la app anterior, sin stock: vale como dañado.
  if (productos.some((p) => p.stock === undefined || p.contado === undefined)) {
    throw new Error('Catálogo del formato anterior');
  }
  return { desde: estado.desde, completo: estado.completo === 1, productos };
}

/** Los productos y, si vienen de una bajada, hasta dónde llegó: todo o nada. */
function escribir(
  mio: Abierto,
  productos: Producto[],
  avance?: { desde: number; hasta: number; completo: boolean },
): Promise<void> {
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
