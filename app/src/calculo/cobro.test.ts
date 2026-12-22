// Lo que se cobra, el vuelto y los billetes (spec 006, CA-1, CA-21 y CA-22; contrato/valores.md,
// «Lo que se cobra» y «Billetes»). Los casos de la regla `venta` corren en `calculo.test.ts`.
import { billetesPara, centimos, cuentaDe, porUnidad, vuelto, type Medio } from '.';
import { BILLETES } from '../tests/valores-venta';

const importes = (...montos: number[]) => montos.map(centimos);

it.each<[number, number, number]>([
  [1, 450, 450],
  [3, 300, 900],
  [5, 30, 150],
  [9999, 9999999, 99989990001],
])('CA-1 · %i a %i céntimos son %i', (cantidad, precio, importe) => {
  expect(porUnidad(cantidad, centimos(precio))).toBe(importe);
});

describe('CA-1 · la cuenta', () => {
  it.each<[string, number[], Medio, number, number, number]>([
    ['CO-01 por unidad', [450, 900, 150], 'efectivo', 1500, 0, 1500],
    ['CO-02: 2.37 en efectivo', [237], 'efectivo', 237, 7, 230],
    ['CO-02: 2.37 con Yape', [237], 'yape_plin', 237, 0, 237],
    ['2.37 con tarjeta', [237], 'tarjeta', 237, 0, 237],
    ['redondea una vez y no por línea', [55, 55, 55], 'efectivo', 165, 5, 160],
    ['4.55 y 1.02 en efectivo', [455, 102], 'efectivo', 557, 7, 550],
    ['el tope con tarjeta', [99990000, 9999], 'tarjeta', 99999999, 0, 99999999],
    ['el tope en efectivo', [99990000, 9999], 'efectivo', 99999999, 9, 99999990],
  ])('%s', (_, montos, medio, montoExacto, redondeo, total) => {
    expect(cuentaDe(importes(...montos), medio)).toEqual({ montoExacto, redondeo, total });
  });

  it('CA-22 · S/ 0.05 en efectivo queda en 0, y con Yape en 5: la pantalla los muestra', () => {
    expect(cuentaDe(importes(5), 'efectivo')).toEqual({ montoExacto: 5, redondeo: 5, total: 0 });
    expect(cuentaDe(importes(5), 'yape_plin')).toEqual({ montoExacto: 5, redondeo: 0, total: 5 });
    expect(cuentaDe(importes(10), 'efectivo')).toEqual({ montoExacto: 10, redondeo: 0, total: 10 });
  });

  it('una venta vacía suma 0', () => {
    expect(cuentaDe([], 'efectivo')).toEqual({ montoExacto: 0, redondeo: 0, total: 0 });
  });
});

it.each<[string, number, number, 'vuelto' | 'falta', number]>([
  ['CO-01: 15.00 con 20', 1500, 2000, 'vuelto', 500],
  ['justo', 1500, 1500, 'vuelto', 0],
  ['falta un céntimo', 1500, 1499, 'falta', 1],
  ['17.00 con 14', 1700, 1400, 'falta', 300],
  ['nada', 1500, 0, 'falta', 1500],
  ['2.30 con 2.37', 230, 237, 'vuelto', 7],
  ['los topes', 1, 99999999, 'vuelto', 99999998],
])('CA-21 · %s', (_, total, pagaCon, tipo, monto) => {
  expect(vuelto(centimos(total), centimos(pagaCon))).toEqual({ tipo, monto });
});

describe('CA-21 · los billetes', () => {
  it.each(BILLETES)('para %i son %j', (total, billetes) => {
    expect(billetesPara(centimos(total))).toEqual(billetes);
  });

  it.each<[string, number, number[]]>([
    ['uno igual al total no sirve: 0.50', 50, [100, 200, 500]],
    ['uno igual al total no sirve: 50.00', 5000, [10000, 20000]],
    ['un múltiplo repetido va una vez: 99.90', 9990, [10000, 20000]],
    ['el múltiplo de 50 es también el de 100: 150.00', 15000, [20000]],
    ['un múltiplo exacto pasa al siguiente: 250.00', 25000, [30000]],
    ['los dos múltiplos: 1234.50', 123450, [125000, 130000]],
    ['0.10', 10, [50, 100, 200]],
    ['ninguno pasa del tope: 999900.00', 99990000, [99995000]],
    ['ninguno pasa del tope: 999950.00', 99995000, []],
    ['ninguno pasa del tope: 999999.99', 99999999, []],
  ])('%s', (_, total, billetes) => {
    expect(billetesPara(centimos(total))).toEqual(billetes);
  });
});
