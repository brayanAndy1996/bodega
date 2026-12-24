// Los textos de un celular (spec 013, CA-18; contrato/valores.md, «Textos en la app»): su nombre,
// cuándo se usó y cuándo entró, con la hora de Lima y sin que la hora se parta en dos renglones.
import type { CelularAbierto } from '@mi-bodega/cliente';

import { conEspacioComun } from './tests/apoyo';
import {
  EL_23,
  INFINIX,
  losTextos,
  MOTO,
  OPPO,
  REDMI,
  SAMSUNG,
  SIN_NOMBRE,
} from './tests/celulares';

beforeEach(() => {
  jest.useFakeTimers();
  jest.setSystemTime(EL_23);
});
afterEach(() => jest.useRealTimers());

const T = {
  nombre: (c: CelularAbierto) => losTextos().nombreDe(c),
  uso: (c: CelularAbierto) => losTextos().cuandoSeUso(c),
  entro: (c: CelularAbierto) => losTextos().cuandoEntro(c),
};
const enLima = (texto: string) => Date.parse(`${texto}-05:00`);
const usado = (texto: string) => ({ ...REDMI, usado: enLima(texto) });
const entro = (texto: string) => ({ ...REDMI, entro: enLima(texto) });

it.each<[CelularAbierto, string, string, string]>([
  [SAMSUNG, 'Samsung SM-A145M', 'Se usó hoy, 10:42 a. m.', 'Entró el 24 de noviembre'],
  [REDMI, 'Redmi 23053RN02A', 'Se usó ayer, 6:15 p. m.', 'Entró el 2 de diciembre'],
  [MOTO, 'Motorola moto g54', 'Se usó ayer, 1:30 p. m.', 'Entró ayer'],
  [OPPO, 'OPPO A17', 'Se usó ayer, 9:05 a. m.', 'Entró el 15 de diciembre'],
  [SIN_NOMBRE, 'Celular sin nombre', 'Se usó el 20 de diciembre, 4:40 p. m.', 'Entró el 8 de noviembre'],
  [INFINIX, 'Infinix', 'Se usó hoy, 10:44 a. m.', 'Entró hoy'],
])('CA-18 · los de los ejemplos: %#', (celular, nombre, uso, entrada) => {
  expect(T.nombre(celular)).toBe(nombre);
  expect(conEspacioComun(T.uso(celular))).toBe(uso);
  expect(conEspacioComun(T.entro(celular))).toBe(entrada);
});

it('sin el campo `modelo`, también «Celular sin nombre»', () => {
  const sinModelo: Partial<CelularAbierto> = { ...REDMI };
  delete sinModelo.modelo;
  expect(T.nombre(sinModelo as CelularAbierto)).toBe('Celular sin nombre');
});

it('el día es el de Lima, también en el filo de la medianoche', () => {
  expect(conEspacioComun(T.uso(usado('2026-12-23T00:00:00')))).toBe('Se usó hoy, 12:00 a. m.');
  expect(conEspacioComun(T.uso(usado('2026-12-22T23:59:59')))).toBe('Se usó ayer, 11:59 p. m.');
  expect(conEspacioComun(T.uso(usado('2026-12-21T23:59:59')))).toBe(
    'Se usó el 21 de diciembre, 11:59 p. m.',
  );
  expect(T.entro(entro('2026-12-23T00:00:00'))).toBe('Entró hoy');
  expect(T.entro(entro('2026-12-22T23:59:59'))).toBe('Entró ayer');
  expect(conEspacioComun(T.entro(entro('2026-12-21T23:59:59')))).toBe('Entró el 21 de diciembre');
});

it('la hora no se parte', () => {
  for (const celular of [SAMSUNG, REDMI, SIN_NOMBRE]) {
    expect(T.uso(celular)).toMatch(/\d:\d\d\u00a0[ap]\.\u00a0m\.$/);
  }
});
