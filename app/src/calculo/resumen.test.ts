// El alto de las barras del resumen (spec 015, CA-15; contrato/valores.md, «En el celular»: vendido ×
// 88 ÷ el mayor de los siete, redondeado; con ventas, 4 como mínimo). Las cuentas van hechas a mano.
import type { Centimos } from './tipos';

const alturas = (vendidos: number[]) =>
  jest
    .requireActual<{ alturas: (vendidos: Centimos[]) => number[] }>('./resumen')
    .alturas(vendidos as Centimos[]);

describe('CA-15 · alturas', () => {
  it.each([
    // Los de P16: el mayor es 87.50. 61.20 × 88 ÷ 87.50 = 61.55, que sube a 62.
    ['los del martes', [6120, 5040, 7980, 8750, 5400, 7630, 5750], [62, 51, 80, 88, 54, 77, 58]],
    // 9.00 × 88 ÷ 176.00 = 4.5 y 11.00 × 88 ÷ 176.00 = 5.5: la mitad sube.
    ['la mitad sube', [900, 1100, 17600, 17600, 17600, 17600, 17600], [5, 6, 88, 88, 88, 88, 88]],
    // Un céntimo contra cien soles no llega ni a 1: con ventas, 4. En 0 no hay barra: la raya de 2
    // en gris la pone la pantalla.
    ['con ventas, 4 como mínimo; sin ventas, 0', [1, 0, 10000, 300, 0, 455, 0], [4, 0, 88, 4, 0, 4, 0]],
    ['un solo día con ventas', [0, 0, 0, 0, 0, 0, 300], [0, 0, 0, 0, 0, 0, 88]],
    ['una semana sin ventas', [0, 0, 0, 0, 0, 0, 0], [0, 0, 0, 0, 0, 0, 0]],
  ])('%s', (_, vendidos, altos) => {
    expect(alturas(vendidos)).toEqual(altos);
  });
});
