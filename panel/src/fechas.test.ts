// CA-18: las fechas se leen día/mes/año, y las horas son las de Lima, esté donde esté la computadora.
import { afterEach, describe, expect, it, vi } from 'vitest';

import { escribirDia, escribirMomento } from './fechas';

afterEach(() => {
  vi.unstubAllEnvs();
});

describe.each(['America/Lima', 'UTC', 'Asia/Tokyo', 'Pacific/Honolulu'])('en %s', (zona) => {
  it.each([
    ['2027-02-06', '06/02/2027'],
    ['2026-12-31', '31/12/2026'],
    ['2028-02-29', '29/02/2028'],
    ['2027-01-01', '01/01/2027'],
  ])('CA-18 · %s se lee «%s»', (dia, texto) => {
    vi.stubEnv('TZ', zona);
    expect(escribirDia(dia)).toBe(texto);
  });

  it.each([
    [Date.UTC(2026, 11, 27, 2, 40), '26/12/2026, 21:40'],
    [Date.UTC(2027, 0, 1, 4, 59, 59), '31/12/2026, 23:59'],
    // La medianoche es 00, no 24.
    [Date.UTC(2027, 0, 1, 5), '01/01/2027, 00:00'],
    [Date.UTC(2027, 1, 6, 14, 5), '06/02/2027, 09:05'],
  ])('CA-18 · el instante %i se lee «%s»', (momento, texto) => {
    vi.stubEnv('TZ', zona);
    expect(escribirMomento(momento)).toBe(texto);
  });
});
