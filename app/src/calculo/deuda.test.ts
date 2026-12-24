// Sumar deudas, con signo (spec 010, CA-18, CA-22 y CA-23; plan.md, «Contratos»;
// contrato/valores.md, «La deuda que se ve»), y pagarlas (spec 011, CA-1, CA-3 y CA-27; «Pagar» y
// «Textos»). Los montos están escritos a mano.
import type { MedioDeCobro, MovimientoDeCuenta } from '@mi-bodega/cliente';

import { deudaConPagos, idDePago } from '../clientes/tests/pagos';
import { centimos } from '.';

/** Una función, para que si falta el archivo falle cada prueba y no todas a la vez. */
const deuda = () => jest.requireActual<typeof import('./deuda')>('./deuda');

describe('`saldo`', () => {
  it.each([0, 1, 2950, -1, -500, Number.MAX_SAFE_INTEGER])('%d vale, también bajo cero', (valor) => {
    expect(deuda().saldo(valor)).toBe(valor);
  });

  it.each([0.5, -12.5, NaN, Infinity, Number.MAX_SAFE_INTEGER + 1])(
    '%d no son céntimos enteros: lanza',
    (valor) => {
      const { saldo } = deuda();
      expect(() => saldo(valor)).toThrow(RangeError);
    },
  );
});

describe('CA-22 · `masFiados`', () => {
  it.each<[string, number, number[], number]>([
    ['12.50 y 17.00 por enviar son 29.50', 1250, [1700], 2950],
    ['sin nada por enviar queda igual', 2950, [], 2950],
    ['CO-06: 22.50 y 17.00 son 39.50', 0, [2250, 1700], 3950],
    ['2.37 no se redondea', 0, [237, 237], 474],
    ['un saldo a favor baja lo que se suma', -500, [1700], 1200],
    ['y puede seguir a favor', -2000, [1700], -300],
    ['el fiado más grande', 99_999_999, [99_999_999], 199_999_998],
  ])('%s', (_, debe, fiados, queda) => {
    const { masFiados, saldo } = deuda();
    expect(masFiados(saldo(debe), fiados.map(centimos))).toBe(queda);
  });
});

describe('CA-23 · `loQueDebe`', () => {
  it.each([
    [2950, 2950],
    [1, 1],
    [0, 0],
    [-1, 0],
    [-2000, 0],
  ])('%d es %d', (debe, hay) => {
    const { loQueDebe, saldo } = deuda();
    expect(loQueDebe(saldo(debe))).toBe(hay);
  });
});

describe('CA-3 · `paraQuedarEnCero`', () => {
  it.each<[debe: number, medio: MedioDeCobro, paga: number]>([
    [2950, 'efectivo', 2950],
    [857, 'efectivo', 850],
    [851, 'efectivo', 850],
    [859, 'efectivo', 850],
    [857, 'yape_plin', 857],
    [857, 'tarjeta', 857],
    [10, 'efectivo', 10],
    // No hay monedas más chicas: en efectivo no hay cómo cobrarlo.
    [9, 'efectivo', 0],
    [7, 'efectivo', 0],
    [7, 'yape_plin', 7],
    [1, 'tarjeta', 1],
    [0, 'efectivo', 0],
    [0, 'yape_plin', 0],
    [-1000, 'efectivo', 0],
    [-1000, 'tarjeta', 0],
    [99_999_999, 'efectivo', 99_999_990],
  ])('debiendo %d con %s es %d', (debe, medio, paga) => {
    expect(deudaConPagos().paraQuedarEnCero(deuda().saldo(debe), medio)).toBe(paga);
  });
});

describe('CA-3 · `pagoDe`, fila por fila', () => {
  it.each<[debe: number, paga: number, medio: MedioDeCobro, sale: object | null]>([
    [2250, 1000, 'efectivo', { redondeo: 0, queda: 1250 }],
    [857, 850, 'efectivo', { redondeo: 7, queda: 0 }],
    [857, 850, 'yape_plin', { redondeo: 0, queda: 7 }],
    [857, 850, 'tarjeta', { redondeo: 0, queda: 7 }],
    [857, 857, 'yape_plin', { redondeo: 0, queda: 0 }],
    [857, 857, 'tarjeta', { redondeo: 0, queda: 0 }],
    [857, 840, 'efectivo', { redondeo: 0, queda: 17 }],
    [857, 857, 'efectivo', null],
    [857, 860, 'efectivo', null],
    [7, 10, 'efectivo', null],
    [7, 0, 'efectivo', null],
    [857, 0, 'yape_plin', null],
    [2000, 1500, 'efectivo', { redondeo: 0, queda: 500 }],
    [500, 1500, 'efectivo', null],
  ])('debe %d y paga %d con %s', (debe, paga, medio, sale) => {
    expect(deudaConPagos().pagoDe(deuda().saldo(debe), centimos(paga), medio)).toEqual(sale);
  });
});

describe('CA-20 · `vueltoDePago`, en efectivo', () => {
  it.each([
    ['debe 22.50 y da 50.00', 2250, 5000, 2750],
    ['debe 8.57 y da 10.00: se le cobran 8.50', 857, 1000, 150],
    ['debe 8.57 y da 8.60', 857, 860, 10],
    ['da justo', 2250, 2250, 0],
  ])('%s', (_, debe, entrega, vuelto) => {
    expect(deudaConPagos().vueltoDePago(deuda().saldo(debe), centimos(entrega))).toBe(vuelto);
  });
});

describe('CA-27 · `aFavor`', () => {
  it.each([
    [-1000, 1000],
    [-1, 1],
    [0, 0],
    [1, 0],
    [2950, 0],
  ])('%d es %d', (debe, tiene) => {
    // `toBe` distingue 0 de -0, que se escribiría «S/ -0.00».
    expect(deudaConPagos().aFavor(deuda().saldo(debe))).toBe(tiene);
  });
});

describe('`loQueVuelve`: lo que entregó más su redondeo', () => {
  it.each([
    [-850, 7, 857],
    [-1000, 0, 1000],
    [-10, 9, 19],
  ])('de %d con %d', (cambio, redondeo, vuelve) => {
    const pago: MovimientoDeCuenta = {
      id: idDePago(1), tipo: 'pago', hora: 1_797_954_120_000, cambio, redondeo, medio: 'efectivo',
    };
    expect(deudaConPagos().loQueVuelve(pago)).toBe(vuelve);
  });
});
