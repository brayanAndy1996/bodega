// Lo que se dice al anular (spec 009, CA-16 y CA-22; contrato/valores.md, «Cuánto dinero devolver»
// y «Mensajes»). Los montos y las frases están escritos a mano.
import type { Pago, VentaDetalle } from '@mi-bodega/cliente';

import { conEspacioComun } from '../acceso/tests/apoyo';
import { AHORA, DIA_MS, guardadaDe, OTRO_MONTO, unDetalle } from './tests/hechas';
import { efectivo, TARJETA, YAPE } from './tests/ventas';

/** Una función, para que si falta una falle cada prueba y no todas a la vez. */
const textos = () => jest.requireActual<typeof import('./textos')>('./textos');

beforeEach(() => {
  jest.useFakeTimers();
  jest.setSystemTime(AHORA);
});
afterEach(() => {
  jest.useRealTimers();
});

describe('CA-16 · cuánto dinero devolver', () => {
  it.each<[string, Pago, number, string, string]>([
    [
      '677 g de papa en efectivo',
      efectivo(500),
      230,
      'Devuelve S/ 2.30 en efectivo.',
      'Había que devolver S/ 2.30 en efectivo.',
    ],
    [
      'lo mismo con Yape',
      YAPE,
      237,
      'Devuelve S/ 2.37 con tu Yape o Plin. La app no lo hace sola.',
      'Había que devolver S/ 2.37 con Yape o Plin.',
    ],
    [
      'CO-01 con tarjeta',
      TARJETA,
      1700,
      'Anula el cobro de S/ 17.00 en tu máquina de tarjetas. La app no lo hace sola.',
      'Había que anular el cobro de S/ 17.00 en la máquina de tarjetas.',
    ],
  ])('%s', (_, pago, total, antes, despues) => {
    // `monto_exacto` es otro a propósito: siempre vale lo que se cobró.
    const venta = unDetalle({ pago, total, monto_exacto: 237, redondeo: 7 });
    expect(conEspacioComun(textos().devuelve(venta))).toBe(antes);
    expect(conEspacioComun(textos().habiaQueDevolver(venta))).toBe(despues);
  });

  it('el monto no se parte en dos renglones', () => {
    expect(textos().devuelve(unDetalle())).toContain('S/\u00a02.30');
    expect(textos().habiaQueDevolver(unDetalle())).toContain('S/\u00a02.30');
  });
});

const VUELVEN = 'Los productos vuelven al stock.';
const NO_SE_DESHACE = 'No se puede deshacer. Si te equivocas, tendrás que vender otra vez.';
const LECHE = 'Leche Gloria 400 g';
const PAN = 'Pan francés';

describe('CA-16 · los avisos de la pregunta, en orden', () => {
  const avisa = (...lineas: VentaDetalle['lineas']) =>
    textos().avisosAlPreguntar(unDetalle({ lineas }));

  it('una venta de hoy que vuelve entera', () => {
    expect(avisa(guardadaDe(LECHE), guardadaDe(PAN), OTRO_MONTO)).toEqual([VUELVEN, NO_SE_DESHACE]);
  });

  it('solo «Otro monto»: no hay productos de qué hablar', () => {
    expect(avisa(OTRO_MONTO)).toEqual([NO_SE_DESHACE]);
  });

  it('la que se contó también vuelve, y se dice', () => {
    expect(
      avisa(guardadaDe(LECHE, 'vuelve_y_se_conto'), guardadaDe(LECHE, 'vuelve_y_se_conto')),
    ).toEqual([
      VUELVEN,
      'Se contó Leche Gloria 400 g después de esta venta. Cuando anules, revisa cuánto queda.',
      NO_SE_DESHACE,
    ]);
  });

  it('nada vuelve: no dice que vuelven', () => {
    expect(avisa(guardadaDe(PAN, 'no_vuelve'))).toEqual([
      'Pan francés no vuelve solo al stock. Cuéntalo después.',
      NO_SE_DESHACE,
    ]);
  });

  it('todo junto, de ayer', () => {
    const venta = unDetalle({
      hora: AHORA - DIA_MS,
      lineas: [
        guardadaDe('Gaseosa 500 ml'),
        guardadaDe(LECHE, 'vuelve_y_se_conto'),
        guardadaDe(PAN, 'no_vuelve'),
      ],
    });
    expect(textos().avisosAlPreguntar(venta)).toEqual([
      VUELVEN,
      'Se contó Leche Gloria 400 g después de esta venta. Cuando anules, revisa cuánto queda.',
      'Pan francés no vuelve solo al stock. Cuéntalo después.',
      'Se restará de lo que vendiste ayer.',
      NO_SE_DESHACE,
    ]);
  });

  it('con varios, cada nombre una vez, hasta tres; luego cuántos más', () => {
    const noVuelven = (...nombres: string[]) =>
      avisa(...nombres.map((nombre) => guardadaDe(nombre, 'no_vuelve')))[0];
    expect(noVuelven(LECHE, PAN, LECHE)).toBe(
      'Leche Gloria 400 g y Pan francés no vuelven solos al stock. Cuéntalos después.',
    );
    expect(noVuelven('A', 'B', 'C')).toBe(
      'A, B y C no vuelven solos al stock. Cuéntalos después.',
    );
    expect(noVuelven('A', 'B', 'C', 'D', 'E', 'F', 'G', 'A')).toBe(
      'A, B, C y 4 más no vuelven solos al stock. Cuéntalos después.',
    );
    expect(avisa(guardadaDe('A', 'vuelve_y_se_conto'), guardadaDe('B', 'vuelve_y_se_conto'))[1]).toBe(
      'Se contaron A y B después de esta venta. Cuando anules, revisa cuánto queda.',
    );
  });

  it.each([
    // El día es el de Lima: a las 04:59:59 UTC del 22 todavía era 21.
    ['2026-12-22T05:00:00Z', null],
    ['2026-12-22T04:59:59Z', 'Se restará de lo que vendiste ayer.'],
    ['2026-12-21T04:59:59Z', 'Se restará de lo que vendiste el 20 de diciembre.'],
  ])('una venta de las %s: «%s»', (hora, dice) => {
    const venta = unDetalle({ hora: Date.parse(hora), lineas: [OTRO_MONTO] });
    expect(textos().avisosAlPreguntar(venta)).toEqual([...(dice ? [dice] : []), NO_SE_DESHACE]);
  });
});

describe('CA-16 · los avisos al terminar', () => {
  it('solo lo que hay que revisar o contar', () => {
    const lineas = [
      guardadaDe('Gaseosa 500 ml'),
      guardadaDe(LECHE, 'vuelve_y_se_conto'),
      guardadaDe(PAN, 'no_vuelve'),
      OTRO_MONTO,
    ];
    const venta = unDetalle({ lineas, anulada: AHORA, hora: AHORA - DIA_MS });
    expect(textos().avisosAlTerminar(venta)).toEqual([
      'Revisa cuánto queda de Leche Gloria 400 g: se contó después de esta venta.',
      'Pan francés no vuelve solo al stock. Cuéntalo después.',
    ]);
  });

  it('si todo volvió, nada', () => {
    const venta = unDetalle({ lineas: [guardadaDe(LECHE), OTRO_MONTO], anulada: AHORA });
    expect(textos().avisosAlTerminar(venta)).toEqual([]);
  });

  it('con dos que se contaron', () => {
    const lineas = [LECHE, PAN].map((nombre) => guardadaDe(nombre, 'vuelve_y_se_conto'));
    expect(textos().avisosAlTerminar(unDetalle({ lineas }))).toEqual([
      'Revisa cuánto queda de Leche Gloria 400 g y Pan francés: se contaron después de esta venta.',
    ]);
  });
});

describe('CA-22 · cómo se llama el día de la lista', () => {
  it.each([
    ['2026-12-22', '2026-12-22', 'Hoy'],
    ['2026-12-21', '2026-12-22', 'Ayer'],
    ['2026-12-20', '2026-12-22', '20 de diciembre'],
    ['2025-12-20', '2026-12-22', '20 de diciembre de 2025'],
    ['2026-12-31', '2027-01-01', 'Ayer'],
    ['2026-12-30', '2027-01-01', '30 de diciembre de 2026'],
    ['2028-02-29', '2028-03-01', 'Ayer'],
    ['2026-02-28', '2026-03-01', 'Ayer'],
  ])('%s, si hoy es %s: «%s»', (dia, hoy, dice) => {
    // El reloj del celular no cuenta: aquí siempre marca el 22 de diciembre de 2026.
    expect(textos().nombreDelDia(dia, hoy)).toBe(dice);
  });
});
