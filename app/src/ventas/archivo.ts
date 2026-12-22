// Qué archivo guarda las ventas (spec 006, contrato/valores.md, «En el celular»). Uno dañado no se
// borra, porque puede tener ventas: se usa el siguiente.
import { getItemAsync, setItemAsync } from 'expo-secure-store';
import { openDatabaseAsync, type SQLiteDatabase } from 'expo-sqlite';

export type Archivo = {
  db: SQLiteDatabase;
  /** Alguno no se pudo leer, y podía tener ventas por enviar. */
  ilegible: boolean;
};

const TABLAS = `
  PRAGMA synchronous = FULL;
  CREATE TABLE IF NOT EXISTS actual (bodega TEXT PRIMARY KEY, datos TEXT NOT NULL);
  CREATE TABLE IF NOT EXISTS ultima (bodega TEXT PRIMARY KEY, datos TEXT NOT NULL);
  CREATE TABLE IF NOT EXISTS cola (id TEXT PRIMARY KEY, bodega TEXT NOT NULL, datos TEXT NOT NULL, rechazo TEXT);
`;
const TODO = `
  SELECT datos FROM actual UNION ALL SELECT datos FROM ultima UNION ALL SELECT datos FROM cola
`;

/** En el almacén seguro: hasta qué número de archivo se llegó. Sin él, solo está el primero. */
const NUMERO = 'archivo_de_ventas';
/** Cuántos más se prueban si ninguno abre. */
const REPUESTOS = 5;

/**
 * El primero que abra, con lo que tengan los demás. Lanza si ninguno abre o si el
 * celular no puede recordar cuál es.
 */
export async function abrirArchivo(): Promise<Archivo> {
  const recordado = Number(await getItemAsync(NUMERO)) || 1;
  let db: SQLiteDatabase | null = null;
  let ilegible = false;
  for (let n = 1; n <= recordado || (!db && n <= recordado + REPUESTOS); n += 1) {
    const otro = await abrirUno(n);
    if (!otro) {
      ilegible = true;
    } else if (db) {
      ilegible = !(await mudar(otro, db)) || ilegible;
    } else {
      // Antes de guardar nada en él: si no, sus ventas podrían quedar olvidadas.
      if (n > recordado) await setItemAsync(NUMERO, String(n));
      db = otro;
    }
  }
  if (!db) throw new Error('Ningún archivo de ventas abre');
  return { db, ilegible };
}

/** `null` si no se puede leer entero. Lanza si es nuevo y el disco no deja escribir. */
async function abrirUno(n: number): Promise<SQLiteDatabase | null> {
  let db: SQLiteDatabase | null = null;
  let nuevo = false;
  try {
    db = await openDatabaseAsync(n === 1 ? 'ventas.db' : `ventas-${n}.db`);
    nuevo = (await db.getFirstAsync('SELECT name FROM sqlite_master')) === null;
    await db.execAsync(TABLAS);
    await db.getAllAsync(TODO);
    return db;
  } catch (error) {
    await db?.closeAsync().catch(() => {});
    // Con el disco lleno, probar otros solo dejaría archivos vacíos.
    if (nuevo) throw error;
    return null;
  }
}

/**
 * Primero se escribe en uno y después se borra del otro: morir en medio no pierde ni repite. Si el
 * otro se usó, fue después: su venta a medias, aunque sea ninguna, reemplaza a la que había.
 */
async function mudar(desde: SQLiteDatabase, hacia: SQLiteDatabase): Promise<boolean> {
  try {
    type Fila = { bodega: string; datos: string };
    const actual = await desde.getAllAsync<Fila>('SELECT * FROM actual');
    const ultima = await desde.getAllAsync<Fila>('SELECT * FROM ultima');
    if (actual.length + ultima.length > 0) await hacia.execAsync('DELETE FROM actual');
    for (const { bodega, datos } of actual) {
      await hacia.runAsync('INSERT OR REPLACE INTO actual VALUES (?, ?)', bodega, datos);
    }
    for (const { bodega, datos } of ultima) {
      await hacia.runAsync('INSERT OR REPLACE INTO ultima VALUES (?, ?)', bodega, datos);
    }
    const ventas = await desde.getAllAsync<{
      id: string;
      bodega: string;
      datos: string;
      rechazo: string | null;
    }>('SELECT * FROM cola');
    for (const { id, bodega, datos, rechazo } of ventas) {
      await hacia.runAsync(
        'INSERT INTO cola VALUES (?, ?, ?, ?) ON CONFLICT (id) DO NOTHING',
        id,
        bodega,
        datos,
        rechazo,
      );
    }
    await desde.execAsync('DELETE FROM actual; DELETE FROM ultima; DELETE FROM cola');
    await desde.closeAsync();
    return true;
  } catch {
    return false;
  }
}
