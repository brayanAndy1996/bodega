import { db, UserError } from './db';

const FORMAT = 'mi-bodega';
const VERSION = 1;
const TABLES = ['products', 'sales', 'movements', 'customers', 'credits', 'settings'] as const;

type Tables = Record<(typeof TABLES)[number], Record<string, unknown>[]>;
export interface Backup {
  format: typeof FORMAT;
  version: number;
  createdAt: number;
  tables: Tables;
}

export function exportBackup(): Promise<Backup> {
  return db.transaction('r', db.tables, async () => {
    const tables = {} as Tables;
    for (const name of TABLES) tables[name] = await db.table(name).toArray();
    return { format: FORMAT, version: VERSION, createdAt: Date.now(), tables };
  });
}

/** Revisa el archivo completo antes de tocar nada. */
export function parseBackup(text: string): Backup {
  let data: Partial<Backup> | null;
  try {
    data = JSON.parse(text);
  } catch {
    data = null;
  }
  if (data?.format !== FORMAT || !data.tables) throw new UserError('Ese archivo no es una copia de Mi Bodega.');
  if ((data.version ?? 0) > VERSION) throw new UserError('Esa copia es de una versión más nueva. Actualiza la app primero.');
  const complete = TABLES.every((name) => {
    const key = name === 'settings' ? 'key' : 'id';
    const rows = data.tables![name];
    return Array.isArray(rows) && rows.every((row) => row && typeof row === 'object' && row[key] !== undefined);
  });
  if (!complete) throw new UserError('La copia está incompleta o dañada.');
  return data as Backup;
}

/** Reemplaza todo lo que hay por la copia. Si algo falla, no cambia nada. */
export function restoreBackup(backup: Backup): Promise<void> {
  return db.transaction('rw', db.tables, async () => {
    const sequences = [
      (await db.settings.get('ownCodeSequence'))?.value,
      backup.tables.settings.find((s) => s.key === 'ownCodeSequence')?.value,
    ].filter((n) => typeof n === 'number');
    for (const name of TABLES) {
      await db.table(name).clear();
      await db.table(name).bulkAdd(backup.tables[name]);
    }
    await db.settings.bulkPut([
      { key: 'ready', value: true },
      { key: 'lastBackupAt', value: backup.createdAt },
      // Las etiquetas impresas después de la copia siguen reservadas.
      { key: 'ownCodeSequence', value: Math.max(0, ...sequences) },
    ]);
  });
}
