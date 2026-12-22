// `expo-sqlite` para Jest: la misma forma, con el SQLite de Node. Los archivos quedan en una
// carpeta temporal, así que cerrar y abrir la app conserva lo guardado.
import { existsSync, mkdirSync, mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { DatabaseSync, type SQLInputValue } from 'node:sqlite';

/** Dónde viven los archivos: una prueba puede dañarlos escribiendo encima. */
export const carpeta = mkdtempSync(path.join(tmpdir(), 'mb-sqlite-'));
/** Si se pone un error, toda operación falla con él, como un celular sin espacio. */
export const falla: { error: Error | null } = { error: null };

type Valores = SQLInputValue[] | [SQLInputValue[]];
const planos = (valores: Valores): SQLInputValue[] => valores.flat();

async function pasar<T>(hacer: () => T): Promise<T> {
  await Promise.resolve();
  if (falla.error) throw falla.error;
  return hacer();
}

class Base {
  constructor(private readonly base: DatabaseSync) {}

  execAsync = (sql: string) => pasar(() => this.base.exec(sql));
  closeAsync = () => pasar(() => this.base.close());
  runAsync = (sql: string, ...valores: Valores) =>
    pasar(() => {
      const { changes, lastInsertRowid } = this.base.prepare(sql).run(...planos(valores));
      return { changes: Number(changes), lastInsertRowId: Number(lastInsertRowid) };
    });
  getAllAsync = <T>(sql: string, ...valores: Valores) =>
    pasar(() => this.base.prepare(sql).all(...planos(valores)) as T[]);
  getFirstAsync = <T>(sql: string, ...valores: Valores) =>
    pasar(() => (this.base.prepare(sql).get(...planos(valores)) as T | undefined) ?? null);

  // Como la real: BEGIN, tarea, COMMIT; no aparta lo que otros escriban mientras tanto.
  withTransactionAsync = async (tarea: () => Promise<void>) => {
    try {
      await this.execAsync('BEGIN');
      await tarea();
      await this.execAsync('COMMIT');
    } catch (error) {
      await this.execAsync('ROLLBACK').catch(() => {});
      throw error;
    }
  };
}

export const openDatabaseAsync = (nombre: string) =>
  pasar(() => new Base(new DatabaseSync(path.join(carpeta, nombre))));

export const deleteDatabaseAsync = (nombre: string) =>
  pasar(() => {
    const ruta = path.join(carpeta, nombre);
    if (!existsSync(ruta)) throw new Error(`Database '${nombre}' not found`);
    for (const fin of ['', '-wal', '-shm', '-journal']) rmSync(ruta + fin, { force: true });
  });

/** Un celular recién instalado: sin archivos ni fallas. */
export function vaciarSqlite() {
  falla.error = null;
  rmSync(carpeta, { recursive: true, force: true });
  mkdirSync(carpeta);
}
