// El costo y la ganancia (spec 005, CA-1 y CA-2; contrato/valores.md, «Costo»). Los casos de la
// regla `costo` de `vectores/calculo.json` corren en `calculo.test.ts`, con las demás reglas.
import { centimos, costoDe, ganancia, uno } from '.';
import { COSTOS } from '../tests/valores-stock';

const compra = (pagado: number, cantidad: number) => ({ pagado, cantidad });

it('CA-2 · «uno» es 1 unidad, o 1 000 gramos si es por kilo', () => {
  expect(uno('unidad')).toBe(1);
  expect(uno('kilo')).toBe(1000);
});

describe('CA-2 · la tabla «Costo»', () => {
  it.each(COSTOS)(
    '$pagado por $llego ($forma) a $precio: cuesta $teCuesta, $tipo $monto',
    ({ forma, pagado, llego, precio, teCuesta, tipo, monto }) => {
      const cuesta = costoDe(uno(forma), compra(pagado, llego));
      expect(cuesta).toBe(teCuesta);
      expect(ganancia(centimos(precio), cuesta)).toEqual({ tipo, monto });
    },
  );

  it('CA-2 · las tres juntas cuestan S/ 10.00, no 3 veces S/ 3.33', () => {
    expect(costoDe(3, compra(1000, 3))).toBe(1000);
  });
});

it.each<[string, number, number, number, number]>([
  ['CO-05: antes', 1, 380, 1, 380],
  ['CO-05: la llegada', 1, 4200, 10, 420],
  ['CO-02: 677 g a S/ 2.50 el kilo', 677, 250, 1000, 169],
  ['la mitad justa sube', 1, 1, 2, 1],
  ['bajo la mitad baja', 1, 1, 3, 0],
  ['de nada', 0, 1000, 3, 0],
  ['gratis', 5, 0, 3, 0],
  ['los topes, sin perder céntimos', 999999, 9999999, 1, 9999989000001],
])('CA-1 · %s', (_, cantidad, pagado, llego, costo) => {
  expect(costoDe(cantidad, compra(pagado, llego))).toBe(costo);
});

it.each<[string, number, number, number]>([
  ['costo negativo', 1, -1, 3],
  ['cantidad negativa', -1, 1000, 3],
  ['llegó 0', 1, 1000, 0],
])('CA-1 · %s: sin resultado, da error', (_, cantidad, pagado, llego) => {
  // Sin esto, una función que no existe también «daría error».
  expect(costoDe(1, compra(1000, 3))).toBe(333);
  expect(() => costoDe(cantidad, compra(pagado, llego))).toThrow();
});

it.each<[number, number, 'gana' | 'pierde' | 'igual', number]>([
  [450, 380, 'gana', 70],
  [450, 451, 'pierde', 1],
  [1, 9999999, 'pierde', 9999998],
  [450, 450, 'igual', 0],
  [450, 0, 'gana', 450],
])('CA-2 · vendiendo a %i lo que costó %i: %s %i, siempre en positivo', (precio, costo, tipo, monto) => {
  expect(ganancia(centimos(precio), centimos(costo))).toEqual({ tipo, monto });
});
