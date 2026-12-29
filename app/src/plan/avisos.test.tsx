// Los avisos antes de vencer (spec 022, CA-15, CA-18 y CA-19; contrato/valores.md, «Avisos antes de vencer»;
// docs/diseno 02m). Uno a la vez, solo al dueño, solo en «Inicio» y nunca con una venta a medias.
import type { MiSuscripcion } from '@mi-bodega/cliente';
import { fireEvent, screen } from 'expo-router/testing-library';

import { avanzar, prepararCelular, volverDelFondo } from '../acceso/tests/apoyo';
import {
  AL_DIA,
  EN_GRACIA,
  EN_PRUEBA,
  RECIEN_BASICO,
  TERMINA_PRONTO,
  VENCIDA,
} from '../acceso/tests/plan';
import { elMartes } from '../acceso/tests/resumen';
import { cerrarApp } from '../productos/tests/catalogo';
import { dibujosALaVista } from '../productos/tests/pantallas';
import { enRojo, nombreLeido } from '../productos/tests/stock';
import {
  botones,
  HOY,
  HUEVO,
  irACobrar,
  irAEscanear,
  irAVenta,
  leido,
  pulsar,
  vender,
} from '../ventas/tests/pantallas';
import { irA, TIENDA_POR_KILO } from '../ventas/tests/ventas';
import { abrir, enterarse, UN_AVISO } from './tests/apoyo';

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
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const avisosDelPlan = () => botones(UN_AVISO).map(nombreLeido);
const conPlan = (suscripcion: MiSuscripcion) => {
  servidor.suscripcion = suscripcion;
  return abrir(servidor);
};
const VER = 'Toca para ver tu plan.';

describe('CA-18 · fila por fila', () => {
  it.each<[string, MiSuscripcion, string]>([
    [
      'en gracia',
      EN_GRACIA,
      'Tu plan terminó. Puedes vender hasta el 11 de febrero. Toca para ver tu plan.',
    ],
    [
      'en gracia tras la prueba: dice lo mismo',
      { ...EN_GRACIA, ultimo_dia: '2027-01-06', vende_hasta: '2027-01-11' },
      'Tu plan terminó. Puedes vender hasta el 11 de enero. Toca para ver tu plan.',
    ],
    [
      'en gracia, el último día',
      { ...EN_GRACIA, vende_hasta_hoy: true },
      'Tu plan terminó. Hoy es el último día para vender. Toca para ver tu plan.',
    ],
    ['recién activado', RECIEN_BASICO, 'Listo. Tu plan es Básico, hasta el 6 de febrero.'],
    [
      'recién activado Negocio',
      { ...AL_DIA, ultimo_dia: '2027-03-01', quedan: 60, cambio_hoy: true },
      'Listo. Tu plan es Negocio, hasta el 1 de marzo.',
    ],
    ['quedan 5', TERMINA_PRONTO, `Tu plan termina el 6 de febrero. ${VER}`],
    ['quedan 2', { ...TERMINA_PRONTO, quedan: 2 }, `Tu plan termina el 6 de febrero. ${VER}`],
    ['queda 1', { ...TERMINA_PRONTO, quedan: 1 }, `Tu plan termina mañana. ${VER}`],
    ['es hoy', { ...TERMINA_PRONTO, quedan: 0 }, `Tu plan termina hoy. ${VER}`],
    ['en prueba, quedan 5', EN_PRUEBA, `Tu prueba gratis termina el 6 de enero. ${VER}`],
    [
      'en prueba, quedan 2',
      { ...EN_PRUEBA, quedan: 2 },
      `Tu prueba gratis termina el 6 de enero. ${VER}`,
    ],
    ['en prueba, queda 1', { ...EN_PRUEBA, quedan: 1 }, `Tu prueba gratis termina mañana. ${VER}`],
    ['en prueba, es hoy', { ...EN_PRUEBA, quedan: 0 }, `Tu prueba gratis termina hoy. ${VER}`],
  ])('%s', async (_, suscripcion, texto) => {
    const app = await conPlan(suscripcion);
    expect(avisosDelPlan()).toEqual([texto]);
    // En el gris de las notas, nunca en rojo.
    expect(enRojo().filter((t) => t.includes('plan') || t.includes('prueba'))).toEqual([]);
    await pulsar(texto);
    expect(app.getPathname()).toBe('/mi-plan');
  });

  it.each<[string, MiSuscripcion, string]>([
    [
      'en gracia y movido hoy, manda la gracia',
      { ...EN_GRACIA, cambio_hoy: true },
      'Tu plan terminó. Puedes vender hasta el 11 de febrero. Toca para ver tu plan.',
    ],
    [
      'movido hoy y quedan 3, manda el cambio',
      { ...TERMINA_PRONTO, quedan: 3, cambio_hoy: true },
      'Listo. Tu plan es Negocio, hasta el 6 de febrero.',
    ],
  ])('uno a la vez: %s', async (_, suscripcion, texto) => {
    await conPlan(suscripcion);
    expect(avisosDelPlan()).toEqual([texto]);
  });
});

/** Que el aviso sí sale con este plan, para que «ninguno» no pase porque falta la función. */
async function saleEnInicio() {
  const app = await conPlan(EN_GRACIA);
  expect(avisosDelPlan()).toHaveLength(1);
  return app;
}

describe('CA-18 · cuándo no sale', () => {
  it.each<[string, MiSuscripcion]>([
    ['quedan 6', { ...TERMINA_PRONTO, quedan: 6 }],
    ['en prueba, quedan 15', { ...EN_PRUEBA, quedan: 15 }],
  ])('%s; a los 5 días, sí', async (_, suscripcion) => {
    await conPlan(suscripcion);
    expect(avisosDelPlan()).toEqual([]);
    servidor.suscripcion = { ...suscripcion, quedan: 5 };
    await volverDelFondo(61);
    expect(avisosDelPlan()).toHaveLength(1);
  });

  it('con una venta a medias no sale; al cobrarla o vaciarla, vuelve', async () => {
    await saleEnInicio();
    await vender([TIENDA_POR_KILO[0]!, 1]);
    expect(avisosDelPlan()).toEqual([]);
    expect(leido()).not.toMatch(/Tu plan/);
    await irAVenta();
    expect(avisosDelPlan()).toEqual([]);
    await pulsar(/^Quitar Leche Gloria/);
    await pulsar(/^(Volver|Inicio)$/);
    expect(avisosDelPlan()).toHaveLength(1);
  });

  it('ni en «Escanear», ni en «Venta actual», ni en «Cobrar»', async () => {
    await saleEnInicio();
    await irAEscanear();
    expect([avisosDelPlan(), leido().includes('Tu plan')]).toEqual([[], false]);
    await pulsar('Volver');
    await vender([TIENDA_POR_KILO[0]!, 1]);
    await irACobrar();
    expect([avisosDelPlan(), leido().includes('Tu plan')]).toEqual([[], false]);
  });

  it('ni a quien no es el dueño', async () => {
    await saleEnInicio();
    await cerrarApp();
    await screen.unmount();
    servidor.esVendedor = true;
    await conPlan(EN_GRACIA);
    expect(avisosDelPlan()).toEqual([]);
    expect(leido()).not.toMatch(/Tu plan|prueba gratis/);
  });

  it('si no llega, no hay aviso; tampoco uno viejo, ni calculado con el reloj del celular', async () => {
    await saleEnInicio();
    servidor.cortado = true;
    await volverDelFondo(61);
    await enterarse();
    expect(avisosDelPlan()).toEqual([]);
    // Pasan los días sin internet: tampoco.
    irA(Date.parse('2027-02-11T15:00:00Z'));
    await volverDelFondo(61);
    expect(leido()).not.toMatch(/Tu plan/);
  });

  it('en «Solo ver» sale la tarjeta y no un aviso', async () => {
    await saleEnInicio();
    servidor.vence({ ...VENCIDA, cambio_hoy: true });
    await enterarse();
    expect(avisosDelPlan()).toEqual([]);
    expect(leido()).toContain('Tu bodega está en «Solo ver»');
  });
});

it.each([
  ['adelantado', 730],
  ['atrasado', -730],
])('CA-15 · con el celular %s 2 años avisa lo mismo', async (_, dias) => {
  servidor.suscripcion = EN_PRUEBA;
  jest.setSystemTime(HOY + dias * 86_400_000);
  const app = await abrir(servidor, '/inicio', TIENDA_POR_KILO, HOY + dias * 86_400_000);
  expect(app.getPathname()).toBe('/inicio');
  expect(avisosDelPlan()).toEqual([
    'Tu prueba gratis termina el 6 de enero. Toca para ver tu plan.',
  ]);
});

describe('02m · con un aviso, lo de vender no baja más de la cuenta', () => {
  it('«Hoy vendiste» va sin la canasta, y con lo mismo que toca', async () => {
    servidor.resumen = elMartes();
    await conPlan(EN_GRACIA);
    expect(avisosDelPlan()).toHaveLength(1);
    expect(leido()).toContain('S/ 57.50');
    expect(botones('Ver resumen')).toHaveLength(1);
    expect(botones('Ver ventas')).toHaveLength(1);
    expect(dibujosALaVista()).not.toEqual(expect.arrayContaining(['canasta']));
  });

  it('sin aviso, la canasta sigue', async () => {
    servidor.resumen = elMartes();
    await conPlan(AL_DIA);
    expect(dibujosALaVista()).toEqual(expect.arrayContaining(['canasta', 'lechuga', 'baguette']));
  });

  it('se vende como siempre: un toque agrega', async () => {
    servidor.suscripcion = EN_GRACIA;
    await abrir(servidor, '/inicio', [...TIENDA_POR_KILO, HUEVO]);
    expect(avisosDelPlan()).toHaveLength(1);
    await fireEvent.press(botones(/^Agregar Huevo/)[0]!);
    await avanzar(300);
    expect(leido()).toContain('Ver venta · S/ 0.70');
  });
});
