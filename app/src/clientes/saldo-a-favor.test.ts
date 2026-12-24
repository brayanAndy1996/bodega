// Los textos con saldo a favor (spec 011, CA-27; contrato/valores.md, «Textos con saldo a favor»),
// con las funciones de `textos.ts` que ya usan «Cobrar», su hoja y «Fiados». Cómo se ven está en las
// pruebas de las pantallas.
import { conEspacioComun } from '../acceso/tests/apoyo';
import { centimos } from '../calculo';
import { AHORA } from '../ventas/tests/hechas';
import { ANGEL, CARMEN, JULIO, laDeuda, losClientes, LUCIA, seVeComo } from './tests/clientes';
import { conEstaDebera, cuandoFio, yaDebe } from './textos';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

const saldo = (valor: number) => laDeuda().saldo(valor);

it.each([
  [-1000, 'Tiene a favor S/ 10.00'],
  [-1, 'Tiene a favor S/ 0.01'],
  [0, 'Sin deuda'],
  [1250, 'Ya debe S/ 12.50'],
])('en «Cobrar» y su hoja, con %d: «%s»', (deuda, dice) => {
  expect(conEspacioComun(yaDebe(saldo(deuda)))).toBe(dice);
});

it.each([
  [-1000, 1200, 'Con esta deberá S/ 2.00'],
  [-1000, 1000, 'Con esta queda en cero'],
  [-1000, 700, 'Le quedarán S/ 3.00 a favor'],
  [0, 1200, 'Con esta deberá S/ 12.00'],
  [1250, 1700, 'Con esta deberá S/ 29.50'],
])('el elegido, con %d y uno de %d: «%s»', (deuda, total, dice) => {
  expect(conEspacioComun(conEstaDebera(saldo(deuda), centimos(total)))).toBe(dice);
});

it.each([
  [-1000, 'Tiene a favor'],
  [0, 'No debe nada'],
])('en «Fiados», con %d: «%s»', (deuda, dice) => {
  expect(cuandoFio(saldo(deuda), AHORA)).toBe(dice);
});

it('en «Fiados» va con los que no deben, por su nombre', () => {
  const lista = [{ ...LUCIA, deuda: -1000 }, ANGEL, JULIO, CARMEN].map((c) => seVeComo(c));
  const { paraFiados } = losClientes();
  expect(paraFiados(lista).map((c) => c.nombre)).toEqual([
    'Sra. Carmen', 'Don Julio del 302', 'Ángel Quispe', 'Lucía Peña',
  ]);
});
