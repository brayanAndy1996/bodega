import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { beforeAll, describe, expect, it } from 'vitest';
import { prepareZXingModule, readBarcodes } from 'zxing-wasm/reader';
import { barRuns, encodeBars } from '../src/lib/bars';
import { isEan13, isEan8, isOwnCode, makeOwnCode, normalizeCode, symbologyFor } from '../src/lib/codes';
import { countryById, guessCountry } from '../src/lib/countries';
import { daysUntil, isoDay } from '../src/lib/dates';
import { composeName } from '../src/lib/lookup';
import { formatMoney, moneyToInput, parseMoney, parseQty, setMoneyCountry } from '../src/lib/money';
import { createScanGate } from '../src/lib/scan-gate';

describe('códigos', () => {
  it('valida el dígito de control', () => {
    expect(isEan13('7751271021975')).toBe(true);
    expect(isEan13('7751271021976')).toBe(false);
    expect(isEan8('96385074')).toBe(true);
  });

  it('genera códigos propios válidos y distintos', () => {
    const codes = Array.from({ length: 500 }, (_, i) => makeOwnCode(i + 1));
    expect(codes.every(isOwnCode)).toBe(true);
    expect(new Set(codes).size).toBe(500);
    expect(isOwnCode('7751271021975')).toBe(false);
  });

  it('trata un UPC-A y su EAN-13 como el mismo producto', () => {
    expect(normalizeCode('036000291452')).toBe('0036000291452');
    expect(normalizeCode('0036000291452')).toBe('0036000291452');
    expect(normalizeCode(' abc-1 ')).toBe('ABC-1');
  });
});

describe('las barras impresas se pueden volver a leer', () => {
  beforeAll(() => {
    const wasm = readFileSync(createRequire(import.meta.url).resolve('zxing-wasm/reader/zxing_reader.wasm'));
    return prepareZXingModule({
      overrides: { wasmBinary: wasm.buffer.slice(wasm.byteOffset, wasm.byteOffset + wasm.byteLength) as ArrayBuffer },
      fireImmediately: true,
    });
  });

  it.each([makeOwnCode(1), makeOwnCode(987654), '7751271021975', '0036000291452', '96385074', 'PAN-01'])('%s', async (code) => {
    const bits = encodeBars(code);
    const [scale, quiet, height] = [3, 12, 60];
    const width = (bits.length + quiet * 2) * scale;
    const data = new Uint8ClampedArray(width * height * 4).fill(255);
    for (const [start, size] of barRuns(bits)) {
      for (let y = 0; y < height; y++) {
        for (let x = (start + quiet) * scale; x < (start + size + quiet) * scale; x++) {
          data.set([0, 0, 0], (y * width + x) * 4);
        }
      }
    }
    const image = { data, width, height, colorSpace: 'srgb' } as ImageData;
    const [result] = await readBarcodes(image, { formats: ['EAN13', 'EAN8', 'UPCA', 'UPCE', 'Code128'] });
    expect(normalizeCode(result.text)).toBe(code);
  });

  it('usa EAN para números de fábrica y Code 128 para el resto', () => {
    expect(symbologyFor('7751271021975')).toBe('EAN13');
    expect(symbologyFor('PAN-01')).toBe('CODE128');
  });
});

describe('dinero', () => {
  it('entiende lo que la gente escribe', () => {
    setMoneyCountry(countryById('PE'));
    expect(parseMoney('2.50')).toBe(250);
    expect(parseMoney('2,5')).toBe(250);
    expect(parseMoney('.5')).toBe(50);
    expect(parseMoney('1,234.50')).toBe(123450);
    expect(parseMoney('1.500')).toBe(150000);
    expect(parseMoney('19.99')).toBe(1999);
    expect(parseMoney('')).toBeNull();
    expect(parseMoney('abc')).toBeNull();
  });

  it('muestra cada moneda a su manera', () => {
    setMoneyCountry(countryById('PE'));
    expect(formatMoney(250)).toBe('S/ 2.50');
    expect(formatMoney(-250)).toBe('-S/ 2.50');
    expect(moneyToInput(1250)).toBe('12.50');
    setMoneyCountry(countryById('CO'));
    expect(formatMoney(1250000)).toBe('$ 12.500');
    expect(parseMoney(moneyToInput(1250000))).toBe(1250000);
    setMoneyCountry(countryById('PE'));
  });

  it('acepta pesos con coma o punto', () => {
    expect(parseQty('1,250')).toBe(1.25);
    expect(parseQty('0.5')).toBe(0.5);
    expect(parseQty('.')).toBeNull();
    expect(parseQty('-1')).toBeNull();
  });
});

describe('nombre sugerido', () => {
  it('junta nombre, marca y contenido sin repetir', () => {
    expect(composeName({ product_name: 'Leche evaporada Gloria', brands: 'Gloria', quantity: '400g' })).toBe('Leche evaporada Gloria 400g');
    expect(composeName({ product_name: 'Nutella', brands: 'Ferrero, Nutella', quantity: '400 g e' })).toBe('Nutella Ferrero 400 g');
    expect(composeName({ brands: 'Gloria' })).toBeNull();
    expect(composeName(undefined)).toBeNull();
  });
});

describe('lector', () => {
  it('pide dos lecturas iguales antes de aceptar', () => {
    const gate = createScanGate();
    expect(gate('A', 0)).toBeNull();
    expect(gate('B', 80)).toBeNull();
    expect(gate('A', 160)).toBeNull();
    expect(gate('A', 240)).toBe('A');
  });

  it('no repite el producto mientras sigue delante de la cámara', () => {
    const gate = createScanGate();
    const accepted = [];
    for (let t = 0; t < 5000; t += 80) accepted.push(gate('A', t));
    expect(accepted.filter(Boolean)).toHaveLength(1);
  });

  it('cuenta otra unidad cuando sale de cámara y vuelve', () => {
    const gate = createScanGate();
    gate('A', 0);
    expect(gate('A', 80)).toBe('A');
    gate('A', 1200);
    expect(gate('A', 1280)).toBe('A');
  });

  it('no alterna entre dos códigos visibles a la vez', () => {
    const gate = createScanGate();
    const accepted = [];
    for (let i = 0; i < 60; i++) accepted.push(gate(i % 6 < 3 ? 'A' : 'B', i * 80));
    expect(accepted.filter(Boolean)).toEqual(['A', 'B']);
  });
});

describe('fechas y país', () => {
  it('cuenta los días hasta el vencimiento con la fecha local', () => {
    const now = new Date(2026, 11, 22, 23, 50).getTime();
    expect(isoDay(now)).toBe('2026-12-22');
    expect(daysUntil('2026-12-22', now)).toBe(0);
    expect(daysUntil('2027-01-01', now)).toBe(10);
    expect(daysUntil('2026-12-20', now)).toBe(-2);
  });

  it('adivina el país por el idioma del celular', () => {
    expect(guessCountry(['es-419', 'es-CO'])).toBe('CO');
    expect(guessCountry(['es'])).toBe('PE');
  });
});
