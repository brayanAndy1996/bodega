// Cuándo cuenta una lectura de la cámara (spec 006, CA-16; contrato/valores.md, «Escanear»). La
// cámara repite cada código muchas veces por segundo.
import { crearLector } from './lector';

const LECHE = '7751271021975';
const GASEOSA = '0036000291452';

let ahora: number;
let lee: (codigo: string) => boolean;
beforeEach(() => {
  ahora = 1_797_954_120_000;
  lee = crearLector(() => ahora);
});

/** Lee esos códigos por turno cada `cada` ms durante `ms`, y dice cuántas contó de cada uno. */
function durante(ms: number, cada: number, ...codigos: string[]): number[] {
  const cuentas = codigos.map(() => 0);
  const lecturas = ms / cada;
  for (let i = 0; i < lecturas; i += 1) {
    const cual = i % codigos.length;
    if (lee(codigos[cual]!)) cuentas[cual]! += 1;
    ahora += cada;
  }
  return cuentas;
}

it('CA-16 · la primera lectura cuenta', () => {
  expect(lee(LECHE)).toBe(true);
  expect(lee(GASEOSA)).toBe(true);
});

it('CA-16 · una etiqueta quieta 10 segundos cuenta una vez', () => {
  expect(durante(10_000, 100, LECHE)).toEqual([1]);
});

it('CA-16 · también si la cámara la lee solo cada 999 ms', () => {
  expect(durante(9_990, 999, LECHE)).toEqual([1]);
});

it.each([
  [999, false],
  [1_000, true],
  [1_001, true],
  [600_000, true],
])('CA-16 · retirada %i ms y vuelta a mostrar: %s', (ms, cuenta) => {
  expect(durante(3_000, 50, LECHE)).toEqual([1]);
  // `durante` deja la hora 50 ms después de la última lectura.
  ahora += ms - 50;
  expect(lee(LECHE)).toBe(cuenta);
});

it('CA-16 · dos juntas, a mil lecturas por segundo, cuentan una cada una', () => {
  expect(durante(10_000, 1, LECHE, GASEOSA)).toEqual([1, 1]);
});

it('CA-16 · leer otra en medio no hace olvidar la primera', () => {
  expect(lee(LECHE)).toBe(true);
  ahora += 400;
  expect(lee(GASEOSA)).toBe(true);
  ahora += 400;
  expect(lee(LECHE)).toBe(false);
  // Los segundos se cuentan por separado.
  ahora += 700;
  expect(lee(GASEOSA)).toBe(true);
  expect(lee(LECHE)).toBe(false);
});

it('CA-16 · 5 iguales, una tras otra, son 5', () => {
  let van = 0;
  for (let i = 0; i < 5; i += 1) {
    van += durante(500, 50, LECHE)[0]!;
    ahora += 1_000;
  }
  expect(van).toBe(5);
});

it('CA-16 · un lector nuevo no recuerda lo del anterior', () => {
  expect(lee(LECHE)).toBe(true);
  expect(crearLector(() => ahora)(LECHE)).toBe(true);
});
