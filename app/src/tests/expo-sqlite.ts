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
 * `sinBorrar`: todo sale bien, menos borrar un archivo (010).
 * `sinCerrar`: todo sale bien, menos cerrar un archivo, que sigue abierto (010).
 * `tras`: cuántas operaciones más salen bien; después fallan todas, como si la app muriera.
 */
export const falla: {
  error: Error | null;
  sinEspacio: boolean;
  sinBorrar: boolean;
  sinCerrar: boolean;
  tras: number | null;
} = {
  error: null,
  sinEspacio: false,
  sinBorrar: false,
  sinCerrar: false,
  tras: null,
};

/** Con una promesa puesta, ninguna operación termina hasta que se resuelva: un disco lento. */
export const disco: { espera: Promise<void> | null } = { espera: null };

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
  if (disco.espera) await disco.espera;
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

/** Lo que muere con un proceso de la app (`otroProceso`): todo lo que haga después falla. */
type Proceso = { vivo: boolean; bases: DatabaseSync[] };
const EL_DE_SIEMPRE: Proceso = { vivo: true, bases: [] };

function exigirVivo(proceso: Proceso) {
  if (!proceso.vivo) throw new Error('Ese proceso de la app ya terminó');
}

class Base {
  constructor(
    private readonly base: DatabaseSync,
    private readonly nombre: string,
    private readonly proceso: Proceso,
  ) {}

  private usar<T>(hacer: () => T): Promise<T> {
    return pasar(() => {
      exigirVivo(this.proceso);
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
      exigirVivo(this.proceso);
      if (falla.sinCerrar) throw new Error('Unable to close the database');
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

const abrirEn = (proceso: Proceso) => (nombre: string) => {
  // «ventas-2.db», «ventas-3.db»…: quien pruebe nombres sin fin no puede colgar las pruebas.
  if (Number(/-(\d+)\.db$/.exec(nombre)?.[1] ?? 0) > 30) return new Promise<Base>(() => {});
  return pasar(() => {
    exigirVivo(proceso);
    const base = new DatabaseSync(path.join(carpeta, nombre));
    proceso.bases.push(base);
    contar(nombre, 1);
    return new Base(base, nombre, proceso);
  });
};

const borrarEn = (proceso: Proceso) => (nombre: string) =>
  pasar(() => {
    exigirVivo(proceso);
    const ruta = path.join(carpeta, nombre);
    if (falla.sinBorrar) throw new Error(`Unable to delete database '${nombre}'`);
    if ((abiertos.get(nombre) ?? 0) > 0) {
      throw new Error(`Unable to delete database '${nombre}' that is currently open`);
    }
    if (!existsSync(ruta)) throw new Error(`Database '${nombre}' not found`);
    for (const fin of ['', '-wal', '-shm', '-journal']) rmSync(ruta + fin, { force: true });
  });

export const openDatabaseAsync = abrirEn(EL_DE_SIEMPRE);
export const deleteDatabaseAsync = borrarEn(EL_DE_SIEMPRE);

/**
 * El `expo-sqlite` de un proceso aparte, que puede morir de golpe: sus archivos se cierran y lo
 * que no llegó a su COMMIT se pierde, como en un celular. Lo usa `ventas/tests/proceso.ts`.
 */
export function otroProceso() {
  const proceso: Proceso = { vivo: true, bases: [] };
  return {
    modulo: { openDatabaseAsync: abrirEn(proceso), deleteDatabaseAsync: borrarEn(proceso) },
    morir() {
      proceso.vivo = false;
      for (const base of proceso.bases) if (base.isOpen) base.close();
      matarProceso();
    },
  };
}

/** Un celular recién instalado: sin archivos ni fallas. */
export function vaciarSqlite() {
  falla.error = null;
  falla.sinEspacio = false;
  falla.sinBorrar = false;
  falla.sinCerrar = false;
  falla.tras = null;
  recibido.length = 0;
  matarProceso();
  rmSync(carpeta, { recursive: true, force: true });
  mkdirSync(carpeta);
}
