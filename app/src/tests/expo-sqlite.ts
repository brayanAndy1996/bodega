// `expo-sqlite` para Jest: la misma forma, con el SQLite de Node. Los archivos quedan en una
// carpeta temporal, así que cerrar y abrir la app conserva lo guardado.
import { existsSync, mkdirSync, mkdtempSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import path from 'node:path';
import { DatabaseSync, type SQLInputValue } from 'node:sqlite';

/** Dónde viven los archivos: una prueba puede dañarlos escribiendo encima. */
export const carpeta = mkdtempSync(path.join(tmpdir(), 'mb-sqlite-'));
/**
 * `error`: toda operación falla con él. `sinEspacio`: se puede leer y borrar, no escribir.
 * `tras`: cuántas operaciones más salen bien; después fallan todas, como si la app muriera.
 */
export const falla: { error: Error | null; sinEspacio: boolean; tras: number | null } = {
  error: null,
  sinEspacio: false,
  tras: null,
};

/** Cada orden que recibió la base, con sus valores, aunque haya fallado (spec 005, CA-23). */
export const recibido: string[] = [];

type Valores = SQLInputValue[] | [SQLInputValue[]];
const planos = (valores: Valores): SQLInputValue[] => valores.flat();
const anotar = (sql: string, valores: Valores = []) =>
  void recibido.push(
    `${sql} ${JSON.stringify(planos(valores), (_, v: unknown) =>
      typeof v === 'bigint' ? String(v) : v,
    )}`,
  );

async function pasar<T>(hacer: () => T): Promise<T> {
  await Promise.resolve();
  if (falla.error) throw falla.error;
  if (falla.tras !== null) {
    if (falla.tras <= 0) throw new Error('La app se cerró');
    falla.tras -= 1;
  }
  return hacer();
}

/** Cuántas veces está abierto cada archivo: el `expo-sqlite` real no borra uno abierto. */
const abiertos = new Map<string, number>();
const contar = (nombre: string, mas: number) =>
  abiertos.set(nombre, (abiertos.get(nombre) ?? 0) + mas);

/** El proceso de la app terminó: ningún archivo queda abierto. */
export const matarProceso = () => abiertos.clear();

class Base {
  constructor(
    private readonly base: DatabaseSync,
    private readonly nombre: string,
  ) {}

  private usar<T>(hacer: () => T): Promise<T> {
    return pasar(() => {
      this.base.exec(`PRAGMA query_only = ${falla.sinEspacio ? 1 : 0}`);
      return hacer();
    });
  }

  execAsync = (sql: string) => {
    anotar(sql);
    return this.usar(() => this.base.exec(sql));
  };
  closeAsync = () =>
    pasar(() => {
      this.base.close();
      contar(this.nombre, -1);
    });
  runAsync = (sql: string, ...valores: Valores) => {
    anotar(sql, valores);
    return this.usar(() => {
      const { changes, lastInsertRowid } = this.base.prepare(sql).run(...planos(valores));
      return { changes: Number(changes), lastInsertRowId: Number(lastInsertRowid) };
    });
  };
  getAllAsync = <T>(sql: string, ...valores: Valores) => {
    anotar(sql, valores);
    return this.usar(() => this.base.prepare(sql).all(...planos(valores)) as T[]);
  };
  getFirstAsync = <T>(sql: string, ...valores: Valores) => {
    anotar(sql, valores);
    return this.usar(
      () => (this.base.prepare(sql).get(...planos(valores)) as T | undefined) ?? null,
    );
  };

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
  pasar(() => {
    const base = new Base(new DatabaseSync(path.join(carpeta, nombre)), nombre);
    contar(nombre, 1);
    return base;
  });

export const deleteDatabaseAsync = (nombre: string) =>
  pasar(() => {
    const ruta = path.join(carpeta, nombre);
    if ((abiertos.get(nombre) ?? 0) > 0) {
      throw new Error(`Unable to delete database '${nombre}' that is currently open`);
    }
    if (!existsSync(ruta)) throw new Error(`Database '${nombre}' not found`);
    for (const fin of ['', '-wal', '-shm', '-journal']) rmSync(ruta + fin, { force: true });
  });

/** Un celular recién instalado: sin archivos ni fallas. */
export function vaciarSqlite() {
  falla.error = null;
  falla.sinEspacio = false;
  falla.tras = null;
  recibido.length = 0;
  matarProceso();
  rmSync(carpeta, { recursive: true, force: true });
  mkdirSync(carpeta);
}
