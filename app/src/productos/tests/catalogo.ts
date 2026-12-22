// Apoyo de las pruebas del catálogo guardado (spec 004). No es una prueba. Quien lo use declara
// los `jest.mock` de `expo-secure-store` y `expo-crypto`, y usa relojes simulados.
import type { Producto, SesionAbierta } from '@mi-bodega/cliente';
import { existsSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import path from 'node:path';
import { DatabaseSync } from 'node:sqlite';

import {
  almacen,
  almacenado,
  avanzar,
  BODEGA,
  cerrarLasVentas,
  OTRO_TOKEN,
  TOKEN,
  uuid,
} from '../../acceso/tests/apoyo';
import { carpeta, matarProceso, recibido } from '../../tests/expo-sqlite';
import { abrirCatalogo, borrarCatalogo, cerrarCatalogo, verCatalogo } from '../catalogo';

export const SESION: SesionAbierta = { token: TOKEN, bodega: BODEGA };
/** Otra cuenta, de otra bodega. */
export const AJENA: SesionAbierta = {
  token: OTRO_TOKEN,
  bodega: { id: uuid(900001), nombre: 'Otra bodega inventada' },
};

/** Deja correr lo pendiente (disco y red simulados) sin llegar a ningún plazo de la app. */
export const correr = () => avanzar(50);

/** La sesión queda guardada en el celular y se abre su catálogo, como al entrar a la app. */
export async function abrirComo(sesion: SesionAbierta = SESION) {
  almacen.set('sesion', JSON.stringify(sesion));
  void abrirCatalogo(sesion);
  await correr();
}

/** Se cierra la app: la memoria se pierde y los archivos quedan. */
export async function cerrarApp() {
  cerrarCatalogo();
  cerrarLasVentas();
  await correr();
  matarProceso();
}

/** Se cierra la app y se vuelve a abrir. */
export async function reabrir(sesion: SesionAbierta = SESION) {
  await cerrarApp();
  await abrirComo(sesion);
}

/** Lo que hace «Salir»: se borra la sesión y el catálogo. */
export async function salirDeLaCuenta() {
  almacen.delete('sesion');
  const borrado = borrarCatalogo();
  await correr();
  await borrado;
}

const porTexto = (a: string, b: string) => (a < b ? -1 : a > b ? 1 : 0);

export const ids = (lista: readonly Producto[]) => lista.map((p) => p.id).sort(porTexto);
/** Lo que hay en memoria, en un orden fijo. */
export const enMemoria = () => [...verCatalogo().productos].sort((a, b) => porTexto(a.id, b.id));

// ---------------------------------------------------------------- el archivo `catalogo.db`

export const rutaDelArchivo = () => path.join(carpeta, 'catalogo.db');
const AUXILIARES = ['-wal', '-shm', '-journal'];

/**
 * Todas las filas de todas las tablas, como texto: sirve con cualquier esquema. Vacío si no hay
 * archivo.
 */
export function enElArchivo(ruta = rutaDelArchivo()): string {
  if (!existsSync(ruta)) return '';
  const base = new DatabaseSync(ruta);
  try {
    const tablas = base
      .prepare("SELECT name FROM sqlite_master WHERE type = 'table'")
      .all() as { name: string }[];
    return tablas
      .flatMap(({ name }) => base.prepare(`SELECT * FROM "${name}"`).all())
      .map((fila) =>
        JSON.stringify(fila, (_, v: unknown) =>
          v instanceof Uint8Array ? Buffer.from(v).toString('utf8') : v,
        ),
      )
      .join('\n');
  } finally {
    base.close();
  }
}

/** Los nombres y códigos de esos productos que aún se pueden leer del archivo. */
export function restosDe(lista: readonly Producto[]): string[] {
  const texto = enElArchivo();
  return lista.flatMap((p) => [p.nombre, p.codigo]).filter((v) => texto.includes(v));
}

/**
 * Spec 005, CA-23: lo que el guardado seguro y SQLite recibieron, más lo que queda en el
 * archivo, que nombre un costo, un pago, un proveedor o una ganancia, o que traiga alguno de
 * esos valores. Conviene usar montos y nombres que no puedan salir de otra cosa.
 */
export function delDuenoEnElCelular(valores: (string | number)[] = []): string[] {
  const textos = [...almacenado, ...recibido, ...almacen.values(), enElArchivo()];
  return textos.filter(
    (texto) =>
      /costo|pagado|proveedor|ganancia/i.test(texto) ||
      valores.some((valor) => texto.includes(String(valor))),
  );
}

/** Un producto como lo guardaba la app de la 004: sin `stock` ni `contado`. */
export type ProductoDeLa004 = Omit<Producto, 'stock' | 'contado'>;

export function comoLa004(producto: Producto): ProductoDeLa004 {
  const viejo: Partial<Producto> = { ...producto };
  delete viejo.stock;
  delete viejo.contado;
  return viejo as ProductoDeLa004;
}

/**
 * Deja en el celular el `catalogo.db` de la app anterior, con sus dos tablas, ya bajado hasta la
 * versión más alta de esa lista. Se llama con la app cerrada. Las filas son las que se pasen:
 * con `comoLa004` van sin `stock` ni `contado`.
 */
export function escribirCatalogoAnterior(
  lista: readonly (ProductoDeLa004 | Producto)[],
  bodega: string = SESION.bodega.id,
) {
  const base = new DatabaseSync(rutaDelArchivo());
  try {
    base.exec(`
      CREATE TABLE estado (bodega TEXT NOT NULL, desde INTEGER NOT NULL, completo INTEGER NOT NULL);
      CREATE TABLE productos (id TEXT PRIMARY KEY, version INTEGER NOT NULL, datos TEXT NOT NULL);
    `);
    const desde = Math.max(0, ...lista.map((p) => p.version));
    base.prepare('INSERT INTO estado VALUES (?, ?, 1)').run(bodega, desde);
    const fila = base.prepare('INSERT INTO productos VALUES (?, ?, ?)');
    for (const p of lista) fila.run(p.id, p.version, JSON.stringify(p));
  } finally {
    base.close();
  }
}

/** El archivo deja de ser una base de datos. */
export function ensuciarArchivo(ruta = rutaDelArchivo()) {
  for (const fin of AUXILIARES) rmSync(ruta + fin, { force: true });
  writeFileSync(ruta, 'esto no es una base de datos\n'.repeat(200));
}

/** Sigue pareciendo una base (cabecera intacta) pero sus páginas están rotas. */
export function romperPaginas(ruta = rutaDelArchivo()) {
  const bytes = readFileSync(ruta);
  bytes.fill(0xff, 100);
  for (const fin of AUXILIARES) rmSync(ruta + fin, { force: true });
  writeFileSync(ruta, bytes);
}
