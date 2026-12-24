// Apoyo de las pruebas de vender (specs 006 y 008). No es una prueba. Sirve con y sin pantallas: los
// productos, cómo se paga, la venta de la app y el archivo `ventas.db`. Quien lo use declara los
// `jest.mock` de `expo-secure-store` y `expo-crypto`, y usa relojes simulados.
//
// - Sin pantallas y con la app muriendo de golpe: `proceso.ts`.
// - Con la app o con el catálogo a la vista: `app.ts`.
//
// Una venta de los cuatro modos se escribe una vez, como la pediría un cliente (`Pedida`), y de
// ahí salen las tres formas: `llevar` la arma, `comoSeGuardan` dice cómo queda en el celular y
// `comoViajan`, qué se envía. Por ejemplo, con `COMPRA`: `await llevar(ventas, ...COMPRA)`.
import type { DatosVenta, Pago, Producto } from '@mi-bodega/cliente';
import { act } from 'expo-router/testing-library';
import { readdirSync, readFileSync } from 'node:fs';
import path from 'node:path';

import { centimos, gramos } from '../../calculo';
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

/** `lineas.ts` entero (008): también una función, para que falle cada prueba y no todas a la vez. */
export const lasLineas = () => jest.requireActual<typeof import('../lineas')>('../lineas');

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
/** 010: queda en su cuenta. */
export const fiadoA = ({ id }: { id: string }): Pago => ({ medio: 'fiado', cliente_id: id });

/** El queso y el azafrán de la 008; la papa es `PAPA`. Los tres por kilo y contados. */
export const QUESO = unProducto(41, {
  nombre: 'Queso fresco',
  se_vende_por: 'kilo',
  precio: 2200,
  stock: 3000,
  contado: true,
});
export const AZAFRAN = unProducto(42, {
  nombre: 'Azafrán molido',
  se_vende_por: 'kilo',
  precio: 900_000,
  stock: 100,
  contado: true,
});
/** La papa de CA-2 y CA-23: 3 kilos en lugar de 2.5. */
export const PAPA_3 = { ...PAPA, stock: 3000 };
/** `TIENDA` con 3 kilos de papa, el queso y el azafrán. */
export const TIENDA_POR_KILO: Producto[] = [LECHE, GASEOSA, PAN, VELA, PAPA_3, QUESO, AZAFRAN];

/** Una línea por unidad como la guarda la venta (008: con su `modo` y su `clave`). */
export const linea = (producto: Producto, cantidad: number, precio = producto.precio) => ({
  clave: producto.id,
  modo: 'unidad' as const,
  producto_id: producto.id,
  nombre: producto.nombre,
  precio,
  cantidad,
});

/** La misma, como la escribían en `ventas.db` la 006 y la 007: campo por campo, en ese orden. */
export const lineaDeLa006 = (producto: Producto, cantidad: number, precio = producto.precio) => ({
  producto_id: producto.id,
  nombre: producto.nombre,
  precio,
  cantidad,
});

/** Lo que puede traer una línea, sin saber su modo: lo que falta es `undefined`. */
export type LineaSuelta = {
  clave?: string;
  modo?: string;
  producto_id?: string;
  nombre?: string;
  precio?: number;
  cantidad?: number;
  gramos?: number;
  monto?: number;
};
/** Las líneas de la app o las que llegaron al servidor, para mirar un campo de todas. */
export const sueltas = (lineas: readonly object[]) => lineas as readonly LineaSuelta[];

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

// ---------------------------------------------------------------- los cuatro modos (008)

/** «677 gramos» y «2 soles», como los pide el cliente. */
export const pesa = (cuantos: number) => ({ modo: 'peso' as const, gramos: gramos(cuantos) });
export const por = (monto: number) => ({ modo: 'monto' as const, monto: centimos(monto) });
type Cuanto = ReturnType<typeof pesa> | ReturnType<typeof por>;

/**
 * Lo que pide el cliente: unidades de un producto; un peso o un monto de algo por kilo; u «Otro
 * monto», en céntimos. Las que no son por unidad llevan la `clave` de su línea.
 */
export type Pedida =
  | [producto: Producto, cantidad: number]
  | [clave: string, producto: Producto, cuanto: Cuanto]
  | [clave: string, otro: number];

type Formas<T> = {
  unidad: (producto: Producto, cantidad: number) => T;
  kilo: (clave: string, producto: Producto, cuanto: Cuanto) => T;
  otro: (clave: string, monto: number) => T;
};
function segun<T>(pedida: Pedida, formas: Formas<T>): T {
  if (pedida.length === 3) return formas.kilo(...pedida);
  const [que, cuanto] = pedida;
  return typeof que === 'string' ? formas.otro(que, cuanto) : formas.unidad(que, cuanto);
}

/** Cómo las guarda la venta, campo por campo (valores.md, «En el celular»). */
export const comoSeGuardan = (...pedidas: Pedida[]): object[] =>
  pedidas.map((pedida) =>
    segun<object>(pedida, {
      unidad: (producto, cantidad) => linea(producto, cantidad),
      kilo: (clave, producto, cuanto) => ({
        clave,
        producto_id: producto.id,
        nombre: producto.nombre,
        precio: producto.precio,
        ...cuanto,
      }),
      otro: (clave, monto) => ({ clave, modo: 'otro', monto }),
    }),
  );

/** Cómo viajan (valores.md, «Las cuatro líneas»). */
export const comoViajan = (...pedidas: Pedida[]): DatosVenta['lineas'] =>
  pedidas.map((pedida) =>
    segun<DatosVenta['lineas'][number]>(pedida, {
      unidad: (producto, cantidad) => enviada(producto, cantidad),
      kilo: (_, producto, cuanto) => ({
        producto_id: producto.id,
        precio: producto.precio,
        ...cuanto,
      }),
      otro: (_, monto) => ({ modo: 'otro', monto }),
    }),
  );

/** Arma esa venta de los cuatro modos, sin pantallas, y espera a que quede guardada. */
export async function llevar(ventas: Ventas, ...pedidas: Pedida[]) {
  await act(() => {
    for (const pedida of pedidas) {
      segun<void>(pedida, {
        unidad: (producto, cantidad) => {
          for (let i = 0; i < cantidad; i += 1) expect(ventas.agregar(producto)).toBe('listo');
        },
        kilo: (...que) => expect(ventas.guardarPesada(...que)).toBe('listo'),
        otro: (clave, monto) =>
          expect(ventas.guardarOtroMonto(clave, centimos(monto))).toBe('listo'),
      });
    }
  });
  await correr();
}

/** Una de cada modo: 4.50 + 2.37 + 2.00 + 3.05 son S/ 11.92; en efectivo, S/ 11.90. */
export const COMPRA: Pedida[] = [
  [LECHE, 1],
  ['pesada', PAPA_3, pesa(677)],
  ['por-soles', PAPA_3, por(200)],
  ['otro', 305],
];
/** Lo que deja `COMPRA` de los 3 kilos de papa: salen 677 g y 571 g. */
export const PAPA_TRAS_COMPRA = 1752;

/** CO-06: 5 leches a 4.50 son S/ 22.50. */
export const CINCO_LECHES: Pedida[] = [[LECHE, 5]];

/** CO-01 completo: 4.50 + 9.00 + 2.00 + 1.50 son S/ 17.00. */
export const CO_01_COMPLETO: Pedida[] = [
  [LECHE, 1],
  [GASEOSA, 3],
  ['papa', PAPA_3, por(200)],
  [PAN, 5],
];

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
