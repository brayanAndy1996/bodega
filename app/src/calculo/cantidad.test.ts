// La cantidad escrita y cómo se escribe (spec 005, CA-18; contrato/valores.md, «Cantidad
// escrita» y «Cómo se dice»). El texto de cada aviso lo pone la pantalla: aquí, el motivo.
import { enPalabras, escribirCantidad, leerCantidad } from '.';
import { CANTIDADES, ESCRITAS, MAL_KILO, MAL_UNIDAD, type Para } from '../tests/valores-stock';

const PARAS: Para[] = ['llega', 'hay'];

describe.each(PARAS)('CA-18 · lo que %s', (para) => {
  it.each(CANTIDADES)('por %s, «%s» son %i', (forma, texto, cantidad) => {
    expect(leerCantidad(texto, forma, para)).toBe(cantidad);
  });

  it.each(MAL_UNIDAD)('por unidad, «%s» da «forma»', (texto) => {
    expect(leerCantidad(texto, 'unidad', para)).toBe('forma');
  });

  it.each(MAL_KILO)('por kilo, «%s» da «forma»', (texto) => {
    expect(leerCantidad(texto, 'kilo', para)).toBe('forma');
  });

  it.each(['', '   '])('«%s» da «vacio», por unidad y por kilo', (texto) => {
    expect(leerCantidad(texto, 'unidad', para)).toBe('vacio');
    expect(leerCantidad(texto, 'kilo', para)).toBe('vacio');
  });

  it.each(['unidad', 'kilo'] as const)('400 cifras por %s dan «alto»', (forma) => {
    expect(leerCantidad('4'.repeat(400), forma, para)).toBe('alto');
  });
});

describe('CA-18 · lo que llega va de 1 a 9 999 unidades o 999 999 gramos', () => {
  it.each<['unidad' | 'kilo', string]>([
    ['unidad', '0'],
    ['unidad', '000'],
    ['kilo', '0'],
    ['kilo', '0.000'],
    ['kilo', '0,0'],
  ])('por %s, «%s» da «cero»', (forma, texto) => {
    expect(leerCantidad(texto, forma, 'llega')).toBe('cero');
  });

  it.each<['unidad' | 'kilo', string, number | 'alto']>([
    ['unidad', '1', 1],
    ['unidad', '9999', 9999],
    ['unidad', '10000', 'alto'],
    ['kilo', '999.999', 999999],
    ['kilo', '1000', 'alto'],
    ['kilo', '1000.000', 'alto'],
  ])('por %s, «%s» da %s', (forma, texto, esperado) => {
    expect(leerCantidad(texto, forma, 'llega')).toBe(esperado);
  });
});

describe('CA-18 · lo que hay va de 0 a 99 999 unidades o 9 999 999 gramos', () => {
  it.each<['unidad' | 'kilo', string, number | 'alto']>([
    ['unidad', '0', 0],
    ['kilo', '0', 0],
    ['kilo', '0.000', 0],
    ['unidad', '10000', 10000],
    ['unidad', '99999', 99999],
    ['unidad', '100000', 'alto'],
    ['kilo', '1000', 1000000],
    ['kilo', '9999.999', 9999999],
    ['kilo', '10000', 'alto'],
  ])('por %s, «%s» da %s', (forma, texto, esperado) => {
    expect(leerCantidad(texto, forma, 'hay')).toBe(esperado);
  });
});

it.each(ESCRITAS)('CA-18 · %i por %s se escribe «%s»', (cantidad, forma, casilla) => {
  expect(escribirCantidad(cantidad, forma)).toBe(casilla);
});

// El 0 no está en la tabla: lo pide el botón «Guardar: hay 0».
it('CA-18 · contar 0 se escribe «0», o «0 kg»', () => {
  expect(escribirCantidad(0, 'unidad')).toBe('0');
  expect(escribirCantidad(0, 'kilo')).toBe('0 kg');
});

it.each(ESCRITAS.filter((fila) => fila[3] !== null))(
  'CA-18 · %i por %s, en «%s»: se lee en palabras',
  (gramos, _forma, _casilla, palabras) => {
    expect(enPalabras(gramos)).toBe(palabras);
  },
);

it.each<[number, string]>([
  [2000, '2 kilos'],
  [2001, '2 kilos y 1 gramo'],
  [999999, '999 kilos y 999 gramos'],
])('CA-18 · %i gramos se leen «%s»', (gramos, palabras) => {
  expect(enPalabras(gramos)).toBe(palabras);
});
