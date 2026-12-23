// De una venta del celular o del servidor a la del papel (spec 028, CA-1 a CA-3, CA-5 y CA-6;
// plan.md, «Contratos»; contrato/papel.md, «Cómo se arma»).
import type { VentaDetalle } from '@mi-bodega/cliente';

import { centimos, gramos } from '../calculo';
import {
  type Ancho,
  BAZAR,
  CO_01,
  CO_01_CELULAR,
  CO_01_SERVIDOR,
  type DelCelular,
  DIFICIL_CELULAR,
  DIFICIL_SERVIDOR,
  efectivo,
  elPapel,
  laVentaDelPapel,
  lima,
  PAPA,
  PAPA_CELULAR,
  PAPA_SERVIDOR,
  ROSITA,
  TARJETA,
  YAPE,
} from './tests/papeles';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

const delCelular = (venta: DelCelular, bodega = ROSITA) =>
  laVentaDelPapel().deEsteCelular(bodega, venta);
const delServidor = (venta: VentaDetalle, bodega = ROSITA) =>
  laVentaDelPapel().delServidor(bodega, venta);

describe('del celular', () => {
  it('CA-1 · CO-01, con los gramos calculados de los 2 soles de papa', () => {
    expect(delCelular(CO_01_CELULAR)).toEqual(CO_01);
  });

  it('CA-2 · CO-02: 677 g en efectivo llevan su redondeo y su vuelto', () => {
    expect(delCelular(PAPA_CELULAR)).toEqual(PAPA);
  });

  it.each([YAPE, TARJETA])('CA-2 · con $medio no hay redondeo ni vuelto', (pago) => {
    expect(delCelular({ ...PAPA_CELULAR, pago, total: centimos(237) })).toEqual({
      ...PAPA,
      ...{ redondeo: 0, total: 237, pago, vuelto: null },
    });
  });

  it('CA-2 · si pagó justo, el vuelto es 0', () => {
    expect(delCelular({ ...PAPA_CELULAR, pago: efectivo(230) })).toMatchObject({ vuelto: 0 });
  });

  it('CA-3 · las cuatro clases de línea, en el orden de la venta', () => {
    const papa = { clave: 'p', producto_id: 'p', nombre: 'Papa amarilla', precio: centimos(350) };
    const venta = delCelular({
      lineas: [
        { clave: 'otro', modo: 'otro', monto: centimos(305) },
        { ...papa, modo: 'peso', gramos: gramos(2000) },
        { ...papa, modo: 'monto', monto: centimos(1) },
        { ...papa, modo: 'unidad', cantidad: 9999 },
      ],
      pago: YAPE,
      // 3.05 + 7.00 + 0.01 + 34 996.50
      total: centimos(3_500_656),
      hora: lima('10:42'),
    });
    expect(venta.lineas).toEqual([
      { cuanto: null, nombre: 'Otro monto', importe: 305 },
      { cuanto: '2 kg', nombre: 'Papa amarilla', importe: 700 },
      { cuanto: '0.003 kg', nombre: 'Papa amarilla', importe: 1 },
      { cuanto: '9999 x', nombre: 'Papa amarilla', importe: 3_499_650 },
    ]);
    expect(venta).toMatchObject({ montoExacto: 3_500_656, redondeo: 0, total: 3_500_656 });
  });
});

describe('del servidor', () => {
  it('CA-1 y CA-2 · CO-01 y CO-02', () => {
    expect(delServidor(CO_01_SERVIDOR)).toEqual(CO_01);
    // Sin el campo `anulada`: la venta vale.
    expect(delServidor(PAPA_SERVIDOR)).toEqual(PAPA);
  });

  it('CA-5 · una anulada lleva la hora en que se anuló', () => {
    expect(delServidor({ ...PAPA_SERVIDOR, anulada: lima('11:05') })).toEqual({
      ...PAPA,
      anulada: lima('11:05'),
    });
  });

  it('CA-2 · si pagó menos que el total del servidor, sin vuelto', () => {
    expect(delServidor({ ...CO_01_SERVIDOR, pago: efectivo(1500) })).toEqual({
      ...CO_01,
      ...{ pago: efectivo(1500), vuelto: null },
    });
  });

  it('copia los montos de la venta: no los vuelve a calcular', () => {
    const rara: VentaDetalle = {
      ...PAPA_SERVIDOR,
      lineas: [{ modo: 'peso', nombre: 'Papa amarilla', gramos: 677, precio: 999, importe: 241, al_anular: 'vuelve' }],
      ...{ monto_exacto: 241, redondeo: 1, total: 240 },
    };
    expect(delServidor(rara)).toMatchObject({
      lineas: [{ cuanto: '0.677 kg', importe: 241 }],
      ...{ montoExacto: 241, redondeo: 1, total: 240, vuelto: 260 },
    });
  });
});

describe('CA-3 y CA-6 · el mismo papel, venga de donde venga', () => {
  const VENTAS: [string, DelCelular, VentaDetalle, string][] = [
    ['CO-01', CO_01_CELULAR, CO_01_SERVIDOR, ROSITA],
    ['677 g', PAPA_CELULAR, PAPA_SERVIDOR, ROSITA],
    ['nombres difíciles', DIFICIL_CELULAR, DIFICIL_SERVIDOR, BAZAR],
  ];
  const bytes = (venta: ReturnType<typeof delCelular>, ancho: Ancho) => {
    const { aBytes, renglonesDe } = elPapel();
    return Buffer.from(aBytes(renglonesDe(venta, ancho), { ancho, letras: 1 })).toString('hex');
  };

  it.each(VENTAS)('%s: del celular y del servidor, los mismos bytes', (_, celular, servidor, bodega) => {
    for (const ancho of [32, 48] as const) {
      expect(bytes(delCelular(celular, bodega), ancho)).toBe(bytes(delServidor(servidor, bodega), ancho));
    }
  });

  it.each(VENTAS)('%s: con costos y sin ellos, los mismos bytes', (_, celular, servidor, bodega) => {
    const costos = { costo: 321, ganancia: 129, proveedor: 'Proveedor inventado' };
    const conCostos = <T extends { lineas: object[] }>(venta: T): T => ({
      ...venta,
      ...costos,
      lineas: venta.lineas.map((linea) => ({ ...linea, ...costos })),
    });
    for (const ancho of [32, 48] as const) {
      const sin = bytes(delServidor(servidor, bodega), ancho);
      expect(bytes(delServidor(conCostos(servidor), bodega), ancho)).toBe(sin);
      expect(bytes(delCelular(conCostos(celular), bodega), ancho)).toBe(sin);
    }
  });
});
