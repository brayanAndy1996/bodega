// Apoyo de las pruebas de vender (spec 006). No es una prueba. Sirve con y sin pantallas: los
// productos, cómo se paga, la venta de la app y el archivo `ventas.db`. Quien lo use declara los
// `jest.mock` de `expo-secure-store` y `expo-crypto`, y usa relojes simulados.
//
// - Sin pantallas y con la app muriendo de golpe: `proceso.ts`.
// - Con la app o con el catálogo a la vista: `app.ts`.
import type { DatosVenta, Pago, Producto } from '@mi-bodega/cliente';
import { act } from 'expo-router/testing-library';
import { readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';

import { correr, enElArchivo } from '../../productos/tests/catalogo';
import { unProducto } from '../../productos/tests/datos';
import { GASEOSA, PAN, PAPA, VELA } from '../../productos/tests/stock';
import { carpeta } from '../../tests/expo-sqlite';

/** `ventas.ts` entero: el de la app que está en pantalla o el de un proceso aparte. */
export type Ventas = typeof import('../ventas');

/**
 * El `ventas.ts` de la app que se ve en pantalla. Es una función para que, si falta el archivo,
 * falle cada prueba y no todas a la vez.
 */
export const laVenta = () => jest.requireActual<Ventas>('../ventas');

// ---------------------------------------------------------------- lo que se vende

/** Con 24 en stock, contada. `GASEOSA` (24 a S/ 3.00) y `PAN` (46 a S/ 0.30), también. */
export const LECHE = unProducto(40, {
  nombre: 'Leche Gloria 400 g',
  precio: 450,
  stock: 24,
  contado: true,
});
export { GASEOSA, PAN, PAPA, VELA };
/** Todo lo de arriba: `VELA` está sin contar y `PAPA` se vende por kilo. */
export const TIENDA: Producto[] = [LECHE, GASEOSA, PAN, VELA, PAPA];

export const efectivo = (paga_con: number): Pago => ({ medio: 'efectivo', paga_con });
export const YAPE: Pago = { medio: 'yape_plin' };
export const TARJETA: Pago = { medio: 'tarjeta' };

/** Una línea como la guarda la venta. */
export const linea = (producto: Producto, cantidad: number, precio = producto.precio) => ({
  producto_id: producto.id,
  nombre: producto.nombre,
  precio,
  cantidad,
});

/** Una línea como viaja. */
export const enviada = (
  producto: Producto,
  cantidad: number,
  precio = producto.precio,
): DatosVenta['lineas'][number] => ({
  modo: 'unidad',
  producto_id: producto.id,
  cantidad,
  precio,
});

/** Agrega cada producto las veces que diga y espera a que quede guardado. */
export async function llenar(ventas: Ventas, ...lineas: [Producto, number][]) {
  await act(() => {
    for (const [producto, cantidad] of lineas) {
      for (let i = 0; i < cantidad; i += 1) expect(ventas.agregar(producto)).toBe('listo');
    }
  });
  await correr();
}

/** CO-01 por unidad: 1 leche, 3 gaseosas y 5 panes son S/ 15.00. */
export const CO_01: [Producto, number][] = [
  [LECHE, 1],
  [GASEOSA, 3],
  [PAN, 5],
];

/** En qué quedó una promesa tras dejar correr disco y red, sin llegar a ningún plazo. */
export async function terminar<T>(promesa: Promise<T>): Promise<T | 'esperando'> {
  let resultado: T | 'esperando' = 'esperando';
  void promesa.then((valor) => {
    resultado = valor;
  });
  await correr();
  return resultado;
}

/** Confirma y devuelve el identificador; falla si la venta no se guardó enseguida. */
export async function confirmada(ventas: Ventas, pago: Pago): Promise<string> {
  let guardada: ReturnType<Ventas['confirmar']> | undefined;
  await act(() => {
    guardada = ventas.confirmar(pago);
  });
  const resultado = await terminar(guardada!);
  if (typeof resultado !== 'object') throw new Error(`Confirmar dio «${resultado}»`);
  return resultado.id;
}

export const TRES_HORAS = 3 * 60 * 60 * 1000;

/** La hora del celular pasa a ser esa. Los temporizadores no corren. */
export const irA = (hora: number) => jest.setSystemTime(hora);

// ---------------------------------------------------------------- los archivos `ventas*.db`

export const rutaDeVentas = (n = 1) =>
  path.join(carpeta, n === 1 ? 'ventas.db' : `ventas-${n}.db`);

/** Los `ventas*.db` que hay en el celular. */
export const archivosDeVentas = () =>
  readdirSync(carpeta)
    .filter((nombre) => /^ventas.*\.db$/.test(nombre))
    .sort();

/** Todas las filas de `ventas.db`, como texto: sirve con cualquier esquema. */
export const enVentas = (n = 1) => enElArchivo(rutaDeVentas(n));

export const bytesDeVentas = (n = 1) => readFileSync(rutaDeVentas(n)).toString('base64');
