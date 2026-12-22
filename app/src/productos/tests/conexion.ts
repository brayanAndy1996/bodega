// Desde cuándo no hay internet (spec 007). No es una prueba. Lee y escribe la tabla `conexion` de
// `catalogo.db`; no importa nada de la app, así que sirve con y sin pantallas.
//
// Para una pantalla «sin internet desde hace N horas»: con la app cerrada,
// `escribirCatalogoAnterior(lista)` y `escribirConexion(…)`; luego `servidor.cortado = true` y
// abrir la app a la hora que toque. El permiso cambia cuando falla el primer intento.
import { existsSync } from 'node:fs';
import { DatabaseSync } from 'node:sqlite';

import { rutaDelArchivo, SESION } from './catalogo';

/** Horas del celular, en milisegundos. */
export type Horas = { lista: number | null; contacto: number; visto: number };

export const SEGUNDO = 1000;
export const MINUTO = 60 * SEGUNDO;
export const HORA = 60 * MINUTO;
export const DIA = 24 * HORA;

/** El lunes 21 de diciembre de 2026, 4:15 p. m. en Lima: el último contacto de CA-9. */
export const LUNES = Date.parse('2026-12-21T21:15:00Z');

/** plan.md, «Valores exactos». */
const TABLA = `CREATE TABLE IF NOT EXISTS conexion
  (bodega TEXT PRIMARY KEY, lista INTEGER, contacto INTEGER NOT NULL, visto INTEGER NOT NULL)`;

/** Deja anotadas esas horas. Lo que no se diga vale lo mismo que `contacto`. */
export function escribirConexion(
  horas: Pick<Horas, 'contacto'> & Partial<Horas>,
  bodega: string = SESION.bodega.id,
) {
  const { contacto, lista = contacto, visto = contacto } = horas;
  const base = new DatabaseSync(rutaDelArchivo());
  try {
    base.exec(TABLA);
    base
      .prepare('INSERT OR REPLACE INTO conexion VALUES (?, ?, ?, ?)')
      .run(bodega, lista, contacto, visto);
  } finally {
    base.close();
  }
}

/** Las filas de `conexion`, tal cual. Vacío si no hay archivo o tabla. */
export function conexionGuardada(): (Horas & { bodega: string })[] {
  if (!existsSync(rutaDelArchivo())) return [];
  const base = new DatabaseSync(rutaDelArchivo(), { readOnly: true });
  try {
    const hay = base.prepare("SELECT 1 FROM sqlite_master WHERE name = 'conexion'").get();
    if (!hay) return [];
    const filas = base.prepare('SELECT * FROM conexion').all();
    // SQLite devuelve objetos sin prototipo: así se comparan con `toEqual` y `toStrictEqual`.
    return filas.map((fila) => ({ ...fila })) as unknown as (Horas & { bodega: string })[];
  } finally {
    base.close();
  }
}
