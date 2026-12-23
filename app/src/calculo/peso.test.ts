// Vender por kilo y por monto (spec 008, CA-1, CA-7, CA-15, CA-16 y CA-19; contrato/valores.md,
// «Topes», «Tablas de cálculo», «Por peso: atajos» y «Por peso: lo escrito»). El texto de cada
// aviso lo pone la pantalla: aquí, el motivo. Los vectores corren en `calculo.test.ts`.
import { centimos, conAtajo, gramos, leerPeso, lineaPorMonto, lineaPorPeso, porMonto } from '.';
import {
  ATAJOS_CHICOS,
  ATAJOS_GRANDES,
  DUDOSO,
  ESCRITO_POR_PESO,
  KILO,
  MONTOS,
  PESOS,
  TOQUES_DE_ATAJO,
} from '../tests/valores-kilo';
import { MAL_KILO } from '../tests/valores-stock';

describe('CA-1 · monto o precio en 0 no tienen resultado', () => {
  it.each([
    [0, 350],
    [200, 0],
    [0, 0],
  ])('%i céntimos a %i el kilo', (monto, precio) => {
    expect(() => porMonto(centimos(monto), centimos(precio))).toThrow(RangeError);
  });
});

describe('CA-7 · una línea por peso', () => {
  it.each(PESOS)('%i g de papa: %s céntimos', (peso, importe) => {
    expect(lineaPorPeso(gramos(peso), centimos(KILO.papa))).toBe(importe);
  });

  it.each<[string, number, number, number | 'cero' | 'alto']>([
    ['0 g no se vende', 0, 350, 'cero'],
    ['0 g de algo caro tampoco', 0, 9_999_999, 'cero'],
    ['1 g de queso son 2 céntimos', 1, 2200, 2],
    ['1 g a S/ 5.00 es medio céntimo, y sube', 1, 500, 1],
    ['1 g a S/ 4.99 no llega', 1, 499, 'cero'],
    ['el tope justo', 999_999, 100, 100_000],
    ['un gramo más', 1_000_000, 100, 'alto'],
    ['mucho más', 677_000_000, 100, 'alto'],
    ['677 kilos de papa', 677_000, 350, 236_950],
  ])('%s', (_, peso, precio, esperado) => {
    expect(lineaPorPeso(gramos(peso), centimos(precio))).toBe(esperado);
  });
});

describe('CA-7 · una línea por monto', () => {
  it.each(MONTOS)('%i céntimos a %i el kilo pesan %i g', (monto, precio, pesa) => {
    expect(lineaPorMonto(centimos(monto), centimos(precio))).toBe(pesa);
  });

  it.each<[string, number, number, number | 'cero' | 'alto']>([
    ['CO-04: S/ 5.00 de queso', 500, 2200, 227],
    ['S/ 0.00 no se vende', 0, 350, 'cero'],
    ['un céntimo de azafrán pesa 1 g, el mínimo', 1, 900_000, 1],
    ['los gramos justos: 999 999', 999_999, 1000, 999_999],
    ['un gramo más', 1_000_000, 1000, 'alto'],
    ['999 999.4 g quedan en el tope', 1_699_999, 1700, 999_999],
    ['999 999.5 g suben y pasan del tope', 1_999_999, 2000, 'alto'],
    ['el monto justo: S/ 99999.99', 9_999_999, 10_000, 'alto'],
    ['el monto justo, si pesa menos', 9_999_999, 20_000, 500_000],
    ['un céntimo más que el tope', 10_000_000, 20_000, 'alto'],
  ])('%s', (_, monto, precio, esperado) => {
    expect(lineaPorMonto(centimos(monto), centimos(precio))).toBe(esperado);
  });
});

describe('CA-16 · lo escrito por peso', () => {
  it.each(ESCRITO_POR_PESO)('«%s» son %i g', (texto, pesa) => {
    expect(leerPeso(texto)).toBe(pesa);
  });

  it.each(DUDOSO)('«%s» se pregunta: %i g o %i g', (texto, enGramos, enKilos) => {
    expect(leerPeso(texto)).toEqual({ gramos: enGramos, kilos: enKilos });
  });

  it.each<[string, number]>([
    ['1', 1000],
    ['0.5', 500],
    ['0,05', 50],
    ['0.001', 1],
    // Con punto o coma son kilos, también de 10 a 999.
    ['10,5', 10_500],
    ['677.', 677_000],
    ['677,0', 677_000],
    ['999.999', 999_999],
    ['  0.677  ', 677],
    [' 1250 ', 1250],
  ])('«%s» también se entiende: %i g', (texto, pesa) => {
    expect(leerPeso(texto)).toBe(pesa);
  });

  it('los espacios alrededor no quitan la duda', () => {
    expect(leerPeso(' 677 ')).toEqual({ gramos: 677, kilos: 677_000 });
  });

  it.each(['', '   '])('«%s» da «vacio»', (texto) => {
    expect(leerPeso(texto)).toBe('vacio');
  });

  it.each(['0', '000', '0.', '0.000', '0,0'])('«%s» da «cero»', (texto) => {
    expect(leerPeso(texto)).toBe('cero');
  });

  it.each([...MAL_KILO, '-3', '3e2', '12 34', '1..5', '５0', '677 g', '٣'])(
    '«%s» da «forma»',
    (texto) => {
      expect(leerPeso(texto)).toBe('forma');
    },
  );

  it.each(['1000000', '1000.', '1000.000', '1000,001', '4'.repeat(400), `${'4'.repeat(400)}.5`])(
    '«%s» da «alto»',
    (texto) => {
      expect(leerPeso(texto)).toBe('alto');
    },
  );
});

describe('CA-15 · los atajos de peso', () => {
  it.each(TOQUES_DE_ATAJO)('había %i g y se toca %i: quedan %i', (habia, atajo, queda) => {
    expect(conAtajo(gramos(habia), gramos(atajo))).toBe(queda);
  });

  const chicos = ATAJOS_CHICOS.map(([, pesa]) => pesa);
  const grandes = ATAJOS_GRANDES.map(([, pesa]) => pesa);

  it('se elige uno de cada fila y se suman; el iluminado se quita', () => {
    for (const grande of [0, ...grandes]) {
      for (const chico of [0, ...chicos]) {
        for (const toca of chicos) {
          const queda = toca === chico ? grande : grande + toca;
          expect([grande, chico, toca, conAtajo(gramos(grande + chico), gramos(toca))]).toEqual([
            grande, chico, toca, queda,
          ]);
        }
        for (const toca of grandes) {
          const queda = toca === grande ? chico : toca + chico;
          expect([grande, chico, toca, conAtajo(gramos(grande + chico), gramos(toca))]).toEqual([
            grande, chico, toca, queda,
          ]);
        }
      }
    }
  });

  // 350 y 600 son dos de la misma fila; 4 000 y 6 000, también: no salen de uno de cada una.
  it.each([1, 99, 350, 600, 1001, 1350, 4000, 4500, 6000, 5751, 999_999])(
    'con %i g, que no salen de los atajos, tocar uno empieza de nuevo',
    (habia) => {
      for (const atajo of [...chicos, ...grandes]) {
        expect(conAtajo(gramos(habia), gramos(atajo))).toBe(atajo);
      }
    },
  );
});
