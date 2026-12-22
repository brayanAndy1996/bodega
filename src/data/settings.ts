import { db } from './db';

export interface Settings {
  ready: boolean;
  storeName: string;
  countryId: string;
  /** Buscar en internet el nombre de los productos nuevos. */
  lookupNames: boolean;
  lastBackupAt: number | null;
}

export const DEFAULT_SETTINGS: Settings = {
  ready: false,
  storeName: '',
  countryId: 'PE',
  lookupNames: true,
  lastBackupAt: null,
};

export async function loadSettings(): Promise<Settings> {
  const rows = await db.settings.toArray();
  const saved = Object.fromEntries(rows.map((r) => [r.key, r.value]));
  return { ...DEFAULT_SETTINGS, ...saved } as Settings;
}

export async function saveSettings(changes: Partial<Settings>): Promise<void> {
  await db.settings.bulkPut(Object.entries(changes).map(([key, value]) => ({ key, value })));
}
