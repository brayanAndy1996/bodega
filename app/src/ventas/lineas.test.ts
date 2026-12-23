// El importe y los gramos de una línea de cualquier modo (spec 008, CA-1, CA-2, CA-3 y CA-21;
// contrato/valores.md, «Las cuatro líneas» y «Tablas de cálculo»; plan.md, «Contratos»). Sin
// archivos ni servidor.
import { readFileSync } from 'node:fs';
import path from 'node:path';

import { centimos } from '../calculo';
import { KILO, MONTOS, PESOS } from '../tests/valores-kilo';
import {
  CO_01_COMPLETO,
  comoSeGuardan,
  COMPRA,
  GASEOSA,
  LECHE,
  lasLineas,
  PAPA_3,
  pesa,
  por,
  QUESO,
} from './tests/ventas';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

type Linea = Parameters<ReturnType<typeof lasLineas>['importeDe']>[0];
const cuentas = (lineas: object[]) => {
  const { importeDe, gramosDe } = lasLineas();
  return lineas.map((l) => [importeDe(l as Linea), gramosDe(l as Linea)]);
};

it('CA-2 · CO-01: por unidad y «otro» no pesan, y los gramos de un monto se calculan', () => {
  expect(cuentas(comoSeGuardan(...CO_01_COMPLETO))).toEqual([
    [450, null],
    [900, null],
    [200, 571],
    [150, null],
  ]);
  expect(cuentas(comoSeGuardan(...COMPRA))).toEqual([
    [450, null],
    [237, 677],
    [200, 571],
    [305, null],
  ]);
});

it('CA-3 · CO-04: S/ 5.00 de queso son 227 g y se cobran S/ 5.00, no S/ 4.99', () => {
  expect(cuentas(comoSeGuardan(['q', QUESO, por(500)], ['p', QUESO, pesa(227)]))).toEqual([
    [500, 227],
    [499, 227],
  ]);
});

it.each(PESOS.filter((fila): fila is [number, number, string] => fila[1] !== 'cero'))(
  '%i g de papa: %i céntimos, y pesa lo que se escribió',
  (peso, importe) => {
    expect(cuentas(comoSeGuardan(['a', PAPA_3, pesa(peso)]))).toEqual([[importe, peso]]);
  },
);

it.each(MONTOS)('%i céntimos a %i el kilo: ese importe y %i g', (monto, precio, pesado) => {
  expect(cuentas(comoSeGuardan(['a', { ...PAPA_3, precio }, por(monto)]))).toEqual([
    [monto, pesado],
  ]);
});

it('CA-21 · con S/ 4.00 el kilo, 677 g son S/ 2.71 y «2 soles» son 500 g', () => {
  const cara = { ...PAPA_3, precio: 400 };
  expect(cuentas(comoSeGuardan(['a', cara, pesa(677)], ['b', cara, por(200)]))).toEqual([
    [271, 677],
    [200, 500],
  ]);
});

it('un precio de kilo nunca se usa como el de una unidad: 3 gaseosas son S/ 9.00', () => {
  expect(cuentas(comoSeGuardan([GASEOSA, 3], [LECHE, 9999]))).toEqual([
    [900, null],
    [4_499_550, null],
  ]);
  expect(KILO.papa).toBe(PAPA_3.precio);
});

// Los mismos 212 casos que pasan Rust y `app/src/calculo`, por el camino que usan las pantallas.
it('CA-1 · los 212 casos de `venta_mixta` dan sus importes y sus gramos', () => {
  const archivo = path.resolve(__dirname, '../../../vectores/calculo.json');
  const { casos } = JSON.parse(readFileSync(archivo, 'utf8')) as {
    casos: {
      id: string;
      regla: string;
      entrada: { lineas: Record<string, unknown>[] };
      esperado: { importes: number[]; gramos: (number | null)[] };
    }[];
  };
  const mixtas = casos.filter((c) => c.regla === 'venta_mixta');
  expect(mixtas).toHaveLength(212);
  for (const { id, entrada, esperado } of mixtas) {
    const lineas = entrada.lineas.map((l, i) => ({
      ...l,
      clave: `${id}-${i}`,
      ...(l.modo === 'otro' ? {} : { producto_id: PAPA_3.id, nombre: PAPA_3.nombre }),
      ...(l.precio === undefined ? {} : { precio: centimos(l.precio as number) }),
    }));
    const salen = cuentas(lineas);
    expect([id, salen.map(([importe]) => importe)]).toEqual([id, esperado.importes]);
    expect([id, salen.map(([, pesado]) => pesado)]).toEqual([id, esperado.gramos]);
  }
});
