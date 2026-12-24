// Sumar deudas, con signo (spec 010, CA-18, CA-22 y CA-23; plan.md, «Contratos»;
// contrato/valores.md, «La deuda que se ve»). Los montos están escritos a mano.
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
