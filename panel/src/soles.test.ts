// CA-18, «Un dato, dos programas»: de lo que se escribe a céntimos, sin decimales de por medio.
import { describe, expect, it } from 'vitest';

import { escribirSoles, leerMonto } from './soles';

describe('CA-18 · leer el monto', () => {
  it.each([
    ['30', 3000],
    ['30.5', 3050],
    ['30,5', 3050],
    ['30.50', 3050],
    ['30,50', 3050],
    ['0', 0],
    ['0.00', 0],
    ['0.05', 5],
    // Con decimales de por medio, estos salen con un céntimo menos.
    ['0.29', 29],
    ['1.15', 115],
    ['8.20', 820],
    ['19.99', 1999],
    ['1001.10', 100110],
    ['99999.99', 9999999],
  ])('«%s» son %i céntimos', (texto, centimos) => {
    expect(leerMonto(texto)).toBe(centimos);
  });

  it.each([
    ...['', ' ', '30.555', '30,555', '-1', '1e3', '30.5.0', '1,234.50', '1.234,50', '0x1F'],
    ...['Infinity', 'NaN', 'treinta', '30 soles', '3 0', '.', ',', '٣٠'],
    ...['30.', '30,', '.5', ',5'],
  ])('«%s» no es un monto', (texto) => {
    expect(leerMonto(texto)).toBeNull();
  });

  it('uno larguísimo no se convierte en otro número', () => {
    const leido = leerMonto('99999999999999999999');
    expect(leido === null || Number.isSafeInteger(leido)).toBe(true);
  });
});

describe('CA-18 · mostrar el monto', () => {
  it.each([
    [3000, 'S/ 30.00'],
    [3050, 'S/ 30.50'],
    [5, 'S/ 0.05'],
    [1999, 'S/ 19.99'],
    [9999999, 'S/ 99999.99'],
  ])('%i céntimos se leen «%s»', (centimos, texto) => {
    expect(escribirSoles(centimos).replace(/\s/g, ' ')).toBe(texto);
  });
});
