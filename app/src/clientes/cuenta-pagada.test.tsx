// 15c «Cuenta» con pagos (spec 011: CA-23, CA-24, CA-25 y CA-27; plan.md, «Pantallas»;
// contrato/valores.md, «Textos de «Cuenta», y el pago»; docs/diseno 15c). La nota del pago sin
// confirmar está en `pagar.test.tsx`; la hoja, en `hoja-pago.test.tsx`.
import tokens from '../../../docs/diseno/tokens.json';
import { avanzar, prepararCelular } from '../acceso/tests/apoyo';
import { cerrarApp } from '../productos/tests/catalogo';
import { colorDe, nombreLeido } from '../productos/tests/stock';
import { dice, diceEnOrden, noDice, tachados, toqueSeco } from '../ventas/tests/anular';
import { apagado } from '../ventas/tests/sin-senal';
import { boton, botones, HOY, leido, pulsar, seLee } from '../ventas/tests/pantallas';
import { irA } from '../ventas/tests/ventas';
import { ANGEL, CARMEN, JULIO, LUCIA } from './tests/clientes';
import {
  abrirEn,
  hay,
  medidasDeSiempre,
  sinInternetDesdeAyer,
  TEXTO_010,
  vuelveLaSenal,
} from './tests/pantallas';
import {
  AYER_6_15,
  carmenPagoUnaParte,
  EL_18,
  julioPagoTodo,
  rutaPagar,
  TEXTO_011 as T,
} from './tests/pantallas-pagos';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  jest.useFakeTimers();
  irA(HOY);
  servidor = prepararCelular();
});
afterEach(async () => {
  medidasDeSiempre();
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const MOVIMIENTO = /^(Se llevó fiado|Pagó|Pago anulado|Fiado anulado)/;
const movimientos = () => botones(MOVIMIENTO).map(nombreLeido);
const abrir = ({ id }: { id: string }) => abrirEn(servidor, `/cuenta/${id}`);
const EL_17 = EL_18 - 86_400_000;

describe('CA-25 · los movimientos', () => {
  it('fiados y pagos, del más nuevo al más antiguo, y el botón debajo de lo que debe', async () => {
    carmenPagoUnaParte(servidor);
    await abrir(CARMEN);
    await seLee('Pagó en efectivo');
    diceEnOrden(
      'Sra. Carmen',
      'Te debe S/ 29.50',
      'Registrar pago',
      'Movimientos',
      'Se llevó fiado', 'Hoy, 10:42 a. m.', 'S/ 17.00',
      'Pagó en efectivo', 'Ayer, 6:15 p. m.', '− S/ 10.00',
      'Se llevó fiado', '18 de diciembre, 9:30 a. m.', 'S/ 22.50',
    );
    expect(movimientos()).toHaveLength(3);
    expect(movimientos()[1]).toMatch(/^Pagó en efectivo, ayer, 6:15\sp\.\sm\..*S\/ 10\.00/i);
    expect(colorDe('− S/ 10.00')).toBe(tokens.color.verde);
    expect(tachados('− S/ 10.00')).toEqual([false]);
    noDice('redondeo', 'Anulad', 'No sabemos', T.aFavor, 'Necesita internet', 'null');
  });

  it('con Yape o Plin y con tarjeta', async () => {
    servidor.clientes = [CARMEN];
    servidor.otroCelularPaga(CARMEN.id, 200, 'yape_plin', AYER_6_15);
    servidor.otroCelularPaga(CARMEN.id, 105, 'tarjeta', HOY);
    await abrir(CARMEN);
    await seLee('Pagó con');
    diceEnOrden('Te debe S/ 9.45', 'Pagó con tarjeta', '− S/ 1.05', 'Pagó con Yape o Plin', '− S/ 2.00');
  });

  it('el redondeo va con su pago, y lo anulado sigue, tachado y sin su hora', async () => {
    servidor.clientes = [{ ...JULIO, deuda: 0, ultima_vez: null }];
    servidor.otroCelularAnula(servidor.otroCelularFia(JULIO.id, 450, EL_17));
    servidor.otroCelularFia(JULIO.id, 857, EL_18);
    const yape = servidor.otroCelularPaga(JULIO.id, 500, 'yape_plin', EL_18 + 60_000);
    servidor.otroCelularAnulaPago(yape);
    servidor.otroCelularPaga(JULIO.id, 850, 'efectivo', AYER_6_15);
    await abrir(JULIO);
    await seLee('Pagó en efectivo');
    diceEnOrden(
      'No te debe nada.',
      'Movimientos',
      'Pagó en efectivo', 'Ayer, 6:15 p. m.', 'más S/ 0.07 de redondeo', '− S/ 8.50',
    );
    diceEnOrden('Pagó con Yape o Plin', 'Anulado', 'Se llevó fiado', '18 de diciembre', 'Anulado');
    noDice('9:31', '17 de diciembre');
    // Los dos valen todavía.
    expect(tachados('S/ 8.57')).toEqual([false]);
    expect(tachados('− S/ 8.50')).toEqual([false]);
    expect(tachados('− S/ 5.00')).toEqual([true]);
    expect(tachados('S/ 4.50')).toEqual([true]);
    expect(movimientos()).toHaveLength(4);
    expect(movimientos()[0]).toContain('S/ 0.07');
    expect(movimientos()[1]).toBe('Pago anulado, S/ 5.00');
    expect(movimientos()[3]).toBe('Fiado anulado, S/ 4.50');
  });

  it('tocar un fiado abre su venta; un pago, su hoja', async () => {
    const { venta } = carmenPagoUnaParte(servidor);
    const app = await abrir(CARMEN);
    await pulsar(/^Pagó en efectivo/);
    expect(app.getPathname()).toBe(`/cuenta/${CARMEN.id}`);
    await boton('Anular pago');
    await pulsar('Cerrar');
    expect(hay('Anular pago')).toBe(0);
    await avanzar(500);
    await pulsar(/^Se llevó fiado.*S\/\s17\.00/);
    expect(app.getPathname()).toBe(`/ventas/${venta}`);
    await seLee('Fiaste');
  });

  it('un fiado anulado también abre su venta', async () => {
    servidor.clientes = [CARMEN];
    const venta = servidor.otroCelularFia(CARMEN.id, 450, AYER_6_15);
    servidor.otroCelularAnula(venta);
    const app = await abrir(CARMEN);
    await pulsar('Fiado anulado, S/ 4.50');
    expect(app.getPathname()).toBe(`/ventas/${venta}`);
  });

  it('lo que cobra otro celular aparece solo', async () => {
    servidor.clientes = [CARMEN];
    await abrir(CARMEN);
    servidor.otroCelularPaga(CARMEN.id, 1000);
    await avanzar(31_000);
    dice('Te debe S/ 2.50', 'Pagó en efectivo', '− S/ 10.00');
  });
});

describe('CA-27 · saldo a favor', () => {
  it('CO-07 · «Tiene a favor S/ 10.00», y no ofrece registrar un pago', async () => {
    servidor.clientes = [{ ...LUCIA, deuda: 0, ultima_vez: null }];
    const venta = servidor.otroCelularFia(LUCIA.id, 1700, HOY - 60_000);
    servidor.otroCelularPaga(LUCIA.id, 1000, 'efectivo', HOY);
    servidor.otroCelularAnula(venta);
    await abrir(LUCIA);
    await seLee('Movimientos');
    diceEnOrden('Lucía Peña', 'Tiene a favor', 'S/ 10.00', T.aFavor, 'Movimientos');
    expect(colorDe('S/ 10.00')).toBe(tokens.color.verde);
    noDice('Te debe', 'No te debe nada', 'S/ -', '−10.00', 'S/ −');
    expect(hay('Registrar pago')).toBe(0);
    expect(movimientos()).toEqual([
      expect.stringMatching(/^Pagó en efectivo.*S\/ 10\.00/), 'Fiado anulado, S/ 17.00',
    ]);
  });

  it('sin deuda tampoco lo ofrece', async () => {
    await abrir(ANGEL);
    await seLee('No te debe nada.');
    expect(hay('Registrar pago')).toBe(0);
    noDice('Tiene a favor', 'Necesita internet');
  });

  it('pagada entera, deja de ofrecerlo; si se anula en otro celular, vuelve', async () => {
    const pago = julioPagoTodo(servidor);
    await abrir(JULIO);
    await seLee('No te debe nada.');
    expect(hay('Registrar pago')).toBe(0);
    servidor.otroCelularAnulaPago(pago);
    await avanzar(31_000);
    dice('Te debe S/ 8.57');
    await boton('Registrar pago');
  });
});

describe('CA-23 · sin internet', () => {
  it('«Registrar pago» está apagado y dice por qué; se enciende solo', async () => {
    const app = await sinInternetDesdeAyer(servidor, { ruta: `/cuenta/${CARMEN.id}` });
    expect(apagado('Registrar pago')).toBe(true);
    diceEnOrden('Te debe S/ 12.50', 'Registrar pago', TEXTO_010.necesita, 'Movimientos');
    await toqueSeco(await boton('Registrar pago'));
    await avanzar(500);
    expect(app.getPathname()).toBe(`/cuenta/${CARMEN.id}`);
    await vuelveLaSenal(servidor);
    expect(apagado('Registrar pago')).toBe(false);
    noDice(TEXTO_010.necesita);
    await pulsar('Registrar pago');
    expect(app.getPathname()).toBe(rutaPagar(CARMEN));
  });

  it('a quien no debe no se le dice que falta internet para pagar', async () => {
    await sinInternetDesdeAyer(servidor, { ruta: `/cuenta/${ANGEL.id}` });
    dice('No te debe nada.');
    expect(hay('Registrar pago')).toBe(0);
    noDice(TEXTO_010.necesita);
  });
});

it('CA-30 · ningún enlace abre la hoja de un pago, ni lo anula', async () => {
  const { pago } = carmenPagoUnaParte(servidor);
  await abrirEn(
    servidor,
    `/cuenta/${CARMEN.id}?pago=${pago}&movimiento=${pago}&hoja=${pago}&abierto=${pago}&anular=si`,
  );
  await seLee('Pagó en efectivo');
  await avanzar(2000);
  expect(hay('Anular pago') + hay('Sí, anular') + hay('Cerrar')).toBe(0);
  expect(leido()).not.toContain(pago);
  expect(servidor.de('anular_pago')).toEqual([]);
  expect(servidor.cliente(CARMEN.id).deuda).toBe(2950);
});
