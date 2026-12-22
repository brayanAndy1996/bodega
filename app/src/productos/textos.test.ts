// Lo que se dice igual en más de una pantalla (spec 006, CA-34 y plan.md, «Pantallas»): los
// montos fijos no se parten en dos renglones, y sin contar es siempre «sin contar».
import { centimos } from '../calculo';
import {
  AVISO_DE_COSTO,
  AVISO_DE_PRECIO,
  enCasilla,
  escribirCosto,
  resumenDeStock,
} from './textos';

it('los montos fijos llevan el espacio que no corta', () => {
  expect(AVISO_DE_PRECIO.cero).toBe('El precio debe ser de S/\u00a00.01 o más.');
  expect(AVISO_DE_PRECIO.alto).toBe('El precio más alto es S/\u00a099999.99.');
  expect(AVISO_DE_COSTO.alto).toBe('Lo más que puedes anotar es S/\u00a099999.99.');
  expect(escribirCosto(centimos(0))).toBe('menos de S/\u00a00.01');
  expect(escribirCosto(centimos(83))).toBe('S/\u00a00.83');
});

it.each([
  [450, '4.50'],
  [5, '0.05'],
  [9999999, '99999.99'],
])('%i en una casilla es «%s», sin «S/» ni espacio', (monto, texto) => {
  expect(enCasilla(monto)).toBe(texto);
});

describe('CA-34 · el stock en medio de una frase', () => {
  it.each<[number, boolean, 'unidad' | 'kilo', string]>([
    [46, true, 'unidad', 'hay 46'],
    [2500, true, 'kilo', 'hay 2.5 kg'],
    [0, true, 'unidad', 'hay 0'],
    [-2, true, 'unidad', 'faltan registrar 2'],
    [-1, true, 'unidad', 'falta registrar 1'],
    [0, false, 'unidad', 'sin contar'],
    [3, false, 'unidad', 'sin contar'],
    [-2, false, 'unidad', 'sin contar'],
    [-14, false, 'unidad', 'sin contar'],
    [-500, false, 'kilo', 'sin contar'],
  ])('%i (contado: %s) por %s dice «%s»', (stock, contado, se_vende_por, dice) => {
    expect(resumenDeStock({ stock, contado, se_vende_por })).toBe(dice);
  });
});
