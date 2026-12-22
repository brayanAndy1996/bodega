// `ventas.db` hecho a mano (spec 007). No es una prueba. Deja en el celular las ventas que habría
// guardado la app de la 006, sin pasar por ella: sirve para colas largas y para probar la
// actualización. Se llama con la app cerrada (antes de `encender`, `abrirPantalla` o `arrancar`),
// y sirve con y sin pantallas. Para la hora del último contacto, `productos/tests/conexion.ts`.
import type { Pago, Producto } from '@mi-bodega/cliente';
import { DatabaseSync } from 'node:sqlite';

import { SESION } from '../../productos/tests/catalogo';
import { linea, rutaDeVentas, YAPE } from './ventas';

type Linea = ReturnType<typeof linea>;

/** Una venta de la cola, como la guardaba la 006. */
export type EnCola = {
  id: string;
  lineas: Linea[];
  pago: Pago;
  total: number;
  hora: number;
  /** El mensaje con que el servidor no la aceptó; `null` si falta enviarla. */
  rechazo: string | null;
};

/** Una fila de `cola` con lo de adentro ya leído. */
export type FilaDeCola = {
  id: string;
  bodega: string;
  datos: Record<string, unknown>;
  rechazo: string | null;
};

/** El identificador de la venta `n` de una cola escrita a mano. */
export const idDeVenta = (n: number) =>
  `00000000-0000-4000-a000-${String(n).padStart(12, '0')}`;

/** La venta `n`: el total lo pone la prueba, para no calcularlo con lo que se prueba. */
export const ventaGuardada = (
  n: number,
  total: number,
  lineas: [Producto, number][],
  cambios: Partial<EnCola> = {},
): EnCola => ({
  id: idDeVenta(n),
  lineas: lineas.map(([producto, cantidad]) => linea(producto, cantidad)),
  pago: YAPE,
  total,
  hora: Date.now(),
  rechazo: null,
  ...cambios,
});

/**
 * `cuantas` ventas de 1 de ese producto, una por segundo; la más nueva, un minuto antes de
 * `hasta`.
 */
export const colaDe = (cuantas: number, producto: Producto, hasta = Date.now()): EnCola[] =>
  Array.from({ length: cuantas }, (_, i) =>
    ventaGuardada(i + 1, producto.precio, [[producto, 1]], {
      hora: hasta - 60_000 - (cuantas - 1 - i) * 1000,
    }),
  );

/** Escribe `ventas.db` con las tres tablas de la 006. Las filas entran en el orden que se pase. */
export function escribirVentasDeLa006(
  que: {
    actual?: { id: string; lineas: Linea[]; cambio: number };
    ultima?: { total: number; vuelto: number; hora: number };
    cola?: EnCola[];
  },
  bodega: string = SESION.bodega.id,
) {
  const base = new DatabaseSync(rutaDeVentas());
  try {
    base.exec(`
      CREATE TABLE IF NOT EXISTS actual (bodega TEXT PRIMARY KEY, datos TEXT NOT NULL);
      CREATE TABLE IF NOT EXISTS ultima (bodega TEXT PRIMARY KEY, datos TEXT NOT NULL);
      CREATE TABLE IF NOT EXISTS cola (id TEXT PRIMARY KEY, bodega TEXT NOT NULL, datos TEXT NOT NULL, rechazo TEXT);
      BEGIN;
    `);
    for (const tabla of ['actual', 'ultima'] as const) {
      if (que[tabla]) {
        base
          .prepare(`INSERT OR REPLACE INTO ${tabla} VALUES (?, ?)`)
          .run(bodega, JSON.stringify(que[tabla]));
      }
    }
    const fila = base.prepare('INSERT OR REPLACE INTO cola VALUES (?, ?, ?, ?)');
    for (const { id, rechazo, ...datos } of que.cola ?? []) {
      fila.run(id, bodega, JSON.stringify(datos), rechazo);
    }
    base.exec('COMMIT');
  } finally {
    base.close();
  }
}

/** Las filas de `cola`, en el orden en que entraron. */
export function filasDeCola(): FilaDeCola[] {
  const base = new DatabaseSync(rutaDeVentas(), { readOnly: true });
  try {
    const filas = base.prepare('SELECT * FROM cola ORDER BY rowid').all() as unknown as (Omit<
      FilaDeCola,
      'datos'
    > & { datos: string })[];
    return filas.map((fila) => ({
      ...fila,
      datos: JSON.parse(fila.datos) as Record<string, unknown>,
    }));
  } finally {
    base.close();
  }
}

/** Las tablas de un archivo de SQLite, con sus columnas: `{ cola: ['id', 'bodega', …] }`. */
export function tablasDe(ruta: string): Record<string, string[]> {
  const base = new DatabaseSync(ruta, { readOnly: true });
  try {
    const tablas = base
      .prepare("SELECT name FROM sqlite_master WHERE type = 'table'")
      .all() as { name: string }[];
    return Object.fromEntries(
      tablas.map(({ name }) => [
        name,
        (base.prepare(`PRAGMA table_info("${name}")`).all() as { name: string }[]).map(
          (columna) => columna.name,
        ),
      ]),
    );
  } finally {
    base.close();
  }
}
