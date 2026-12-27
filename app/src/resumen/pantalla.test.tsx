// 16b «Resumen» (spec 015: CA-13, CA-14, CA-15, CA-16, CA-18 y CA-19; plan.md, «Pantallas»;
// contrato/valores.md, «Textos en la app»; docs/diseno 16b). Las cifras son las del martes, escritas a
// mano en `acceso/tests/resumen.ts`.
import type { MasVendido, Periodo } from '@mi-bodega/cliente';
import { router } from 'expo-router';
import { act } from 'expo-router/testing-library';

import { avanzar, prepararCelular, tocable, volverDelFondo } from '../acceso/tests/apoyo';
import {
  conHoy,
  elMartes,
  LECHE_VENDIDA,
  vendidoDe,
} from '../acceso/tests/resumen';
import { cerrarApp } from '../productos/tests/catalogo';
import { dibujosALaVista } from '../productos/tests/pantallas';
import { enRojo, seLeen } from '../productos/tests/stock';
import { dice, diceEnOrden, junto, noDice } from '../ventas/tests/anular';
import { colaDe, escribirVentasDeLa006 } from '../ventas/tests/archivos';
import { otraBodega, unaDe } from '../ventas/tests/marcadas';
import {
  abrirInicio,
  boton,
  botones,
  HOY,
  marcada,
  opciones,
  pulsar,
} from '../ventas/tests/pantallas';
import { GASEOSA, irA, TIENDA_POR_KILO } from '../ventas/tests/ventas';
import {
  abrirCon,
  barras,
  elegido,
  pedidos,
  periodo,
  TEXTO_015 as T,
} from './tests/apoyo';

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
  servidor.productos = TIENDA_POR_KILO;
  servidor.resumen = elMartes();
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const abrir = () => abrirCon(servidor);
const NADA = {
  ventas: 0,
  vendido: 0,
  efectivo: 0,
  fiado: 0,
  de_pagos: 0,
  devuelto: 0,
  mas_vendidos: [],
} satisfies Partial<Periodo>;
const soloCon = (mas_vendidos: MasVendido[], vendido = 450): Partial<Periodo> => ({
  ...NADA,
  ventas: 1,
  vendido,
  mas_vendidos,
});

describe('CA-13 · cómo se llega y los periodos', () => {
  it('desde la barra: se dice elegida, abre en «Hoy», y «Inicio» regresa', async () => {
    const app = await abrirInicio(servidor, TIENDA_POR_KILO);
    expect(marcada(await boton('Resumen'))).toBe(false);
    await pulsar('Resumen');
    expect(app.getPathname()).toBe('/resumen');
    expect(marcada(await boton('Resumen'))).toBe(true);
    expect(marcada(await boton('Inicio'))).toBe(false);
    expect(await elegido('Hoy')).toBe(true);
    dice('Vendiste', 'S/ 57.50');
    await pulsar('Inicio');
    expect(app.getPathname()).toBe('/inicio');
  });

  it('desde «Ver resumen» de «Inicio», con las mismas cifras y sin pedir otra vez', async () => {
    const app = await abrirInicio(servidor, TIENDA_POR_KILO);
    await pulsar('Ver resumen');
    expect(app.getPathname()).toBe('/resumen');
    expect(await elegido('Hoy')).toBe(true);
    expect(pedidos(servidor)).toEqual([1, 0]);
  });

  it('cambiar de periodo no pide nada, y al volver a entrar está otra vez en «Hoy»', async () => {
    const app = await abrirInicio(servidor, TIENDA_POR_KILO);
    await pulsar('Resumen');
    await periodo('7 días');
    expect(await elegido('7 días')).toBe(true);
    expect(await elegido('Hoy')).toBe(false);
    await periodo('Este mes');
    await periodo('Hoy');
    await periodo('Este mes');
    await avanzar(1000);
    expect(pedidos(servidor)).toEqual([1, 0]);
    await pulsar('Inicio');
    await pulsar('Resumen');
    expect(app.getPathname()).toBe('/resumen');
    expect(await elegido('Hoy')).toBe(true);
    dice('S/ 57.50');
  });

  it('tiene «Ajustes»', async () => {
    const app = await abrir();
    await pulsar('Ajustes');
    expect(app.getPathname()).toBe('/ajustes');
  });
});

describe('CA-14 · el martes', () => {
  it('hoy: vendido, los tres cuadros y el aviso de costo, en su orden', async () => {
    await abrir();
    await seLeen('S/ 14.25', 'ganancia');
    await seLeen('5', 'ventas');
    await seLeen('S/ 24.70', 'en efectivo');
    diceEnOrden(
      'Resumen', 'Hoy', '7 días', 'Este mes',
      'Vendiste', 'S/ 57.50',
      'ganancia', 'ventas', 'en efectivo',
      T.sinCosto('S/ 4.90'),
      T.barras,
      T.productos,
      'Leche Gloria 400 g', '· 5', 'S/ 22.50',
      'Salsa de tomate', '· 3', 'S/ 8.40',
      'Gaseosa 500 ml', '· 2', 'S/ 6.00',
      T.cuadrar,
      T.fiado('S/ 15.00'),
      T.dePagos('S/ 8.50'),
      T.devuelto('S/ 2.30'),
    );
    noDice(T.conCifrasSinInternet, 'enviar', T.sinVentasHoy, T.probar);
    expect(enRojo()).toEqual([]);
  });

  it.each([
    ['7 días', 'S/ 466.70', 'S/ 126.60', '18', 'S/ 267.60', ['Queso fresco', '· 13.301 kg', 'S/ 292.63', 'Leche Gloria 400 g', '· 29', 'S/ 130.50', 'Papa amarilla', '· 3.126 kg', 'S/ 10.94']],
    ['Este mes', 'S/ 1000.00', 'S/ 274.32', '20', 'S/ 665.90', ['Queso fresco', '· 31.406 kg', 'S/ 690.93', 'Leche Gloria 400 g', '· 59', 'S/ 265.50', 'Papa amarilla', '· 3.126 kg', 'S/ 10.94']],
  ] as const)('%s', async (cual, vendido, ganancia, ventas, efectivo, productos) => {
    await abrir();
    await periodo(cual);
    await seLeen(ventas, 'ventas');
    diceEnOrden('Vendiste', vendido);
    dice(T.sinCosto('S/ 4.90'), T.fiado('S/ 23.57'), T.dePagos('S/ 8.50'), T.barras);
    diceEnOrden(T.productos, ...productos, T.cuadrar);
    noDice('Anulaste', 'Salsa de tomate');
    // Un monto largo puede quitar la moneda: se mira la cifra.
    dice(ganancia.slice(3), efectivo.slice(3));
  });

  it.each([
    ['pérdida, en rojo', conHoy(soloCon([LECHE_VENDIDA(1, 450)]), -50, 0), ['S/ 0.50', 'pérdida'], ['S/ 0.50']],
    ['ganancia en cero, sin rojo', conHoy(soloCon([LECHE_VENDIDA(1, 450)]), 0, 0), ['S/ 0.00', 'ganancia'], []],
  ])('%s', async (_, resumen, cuadro, rojos) => {
    servidor.resumen = resumen;
    await abrir();
    await seLeen(...cuadro);
    await seLeen('1', 'venta');
    for (const rojo of rojos) expect(enRojo().map((t) => t.replace(/\u00a0/g, ' '))).toContain(rojo);
    if (!rojos.length) expect(enRojo()).toEqual([]);
    noDice('−', '-0.50', 'costo anotado');
    if (rojos.length) {
      // 016: la tarjeta «Gastos» tiene que decir su texto, que nombra la ganancia. Quitado ese texto,
      // una sola vez, la pantalla no puede decir «ganancia» en ningún otro lado.
      const NO_RESTADOS = 'No están restados de tu ganancia ni de tu efectivo.';
      dice(NO_RESTADOS);
      expect(junto().replace(junto(NO_RESTADOS), '')).not.toContain('ganancia');
    }
  });

  it('CA-3 · ganancia vacía: «—» y su aviso, no el de lo que falta', async () => {
    servidor.resumen = conHoy(soloCon([], 300), null, 305);
    await abrir();
    await seLeen('—', 'ganancia');
    dice(T.gananciaVacia);
    noDice(T.sinCosto('S/ 3.05'), 'No está en tu ganancia');
  });

  it('sin nada sin costo, no se dice nada del costo', async () => {
    servidor.resumen = conHoy({}, 1425, 0);
    await abrir();
    await seLeen('S/ 14.25', 'ganancia');
    noDice('costo anotado');
  });

  it('solo «Otro monto»: no sale «Lo que más vendiste» ni «no hay ventas»', async () => {
    servidor.resumen = conHoy(soloCon([], 300), null, 305);
    await abrir();
    dice('Vendiste', 'S/ 3.00');
    noDice(T.productos, T.sinVentasHoy);
  });

  it('por kilo y de las dos formas', async () => {
    servidor.resumen = conHoy(
      soloCon([
        vendidoDe(41, 'Queso fresco', 4300, { gramos: 1500, unidades: 3 }),
        vendidoDe(21, 'Papa amarilla', 400, { gramos: 1142 }),
        vendidoDe(1, 'Pan francés', 300, { unidades: 20 }),
      ]),
    );
    await abrir();
    diceEnOrden(
      'Queso fresco', '· 3 y 1.5 kg', 'S/ 43.00',
      'Papa amarilla', '· 1.142 kg', 'S/ 4.00',
      'Pan francés', '· 20', 'S/ 3.00',
    );
  });

  it.each([
    ['Hoy', T.sinVentasHoy, 'de_hoy'],
    ['7 días', T.sinVentasSemana, 'de_7_dias'],
    ['Este mes', T.sinVentasMes, 'del_mes'],
  ] as const)('sin ventas, %s: su texto, la canasta, ceros y nada más', async (cual, texto, clave) => {
    const resumen = elMartes();
    resumen.resumen[clave] = { ...resumen.resumen[clave], ...NADA };
    resumen[clave] = { ganancia: 0, sin_costo: 0, gastos: 0 };
    servidor.resumen = resumen;
    await abrir();
    await periodo(cual);
    await seLeen('S/ 0.00', 'ganancia');
    await seLeen('0', 'ventas');
    await seLeen('S/ 0.00', 'en efectivo');
    dice(texto, T.barras);
    // Lo que está en 0 no se dice, y sin nada que decir no sale la tarjeta.
    noDice(T.productos, T.cuadrar, 'fue fiado', 'pagos de fiados', 'Anulaste', 'costo anotado');
    expect(dibujosALaVista()).toContain('canasta');
  });

  it('sin ventas hoy pero con lo devuelto de antes: se dice para cuadrar', async () => {
    servidor.resumen = conHoy({ ...NADA, devuelto: 1700 }, 0, 0);
    await abrir();
    diceEnOrden(T.sinVentasHoy, T.cuadrar, T.devuelto('S/ 17.00'));
    noDice('fue fiado', 'pagos de fiados');
  });

  it('solo pagos: el efectivo pasa de lo vendido', async () => {
    servidor.resumen = conHoy({ ...NADA, efectivo: 850, de_pagos: 850 }, -7, 0);
    await abrir();
    await seLeen('S/ 8.50', 'en efectivo');
    await seLeen('S/ 0.07', 'pérdida');
    dice(T.sinVentasHoy, T.dePagos('S/ 8.50'));
    noDice('fue fiado', 'Anulaste');
  });
});

describe('CA-15 · las barras', () => {
  const DICHO =
    'Ventas por día: miércoles S/ 61.20, jueves S/ 50.40, viernes S/ 79.80, sábado S/ 87.50, domingo S/ 54.00, lunes S/ 76.30, hoy S/ 57.50';

  it('miden lo de su regla, el lector dice los siete montos y van con su día', async () => {
    await abrir();
    expect(barras()).toEqual({ dicho: DICHO, altos: [62, 51, 80, 88, 54, 77, 58] });
    diceEnOrden(T.barras, 'mié', 'jue', 'vie', 'sáb', 'dom', 'lun', 'hoy');
  });

  it('son siempre las de los últimos 7 días, sea cual sea el periodo', async () => {
    await abrir();
    for (const cual of ['7 días', 'Este mes'] as const) {
      await periodo(cual);
      expect(barras()).toEqual({ dicho: DICHO, altos: [62, 51, 80, 88, 54, 77, 58] });
    }
  });

  it('otra semana, a caballo de dos años, con días sin ventas: en 0, una raya de 2', async () => {
    irA(Date.parse('2027-01-03T15:42:00Z'));
    const resumen = elMartes();
    resumen.resumen.hoy = '2027-01-03';
    resumen.resumen.dias = ['2026-12-28', '2026-12-29', '2026-12-30', '2026-12-31', '2027-01-01', '2027-01-02', '2027-01-03'].map(
      (dia, i) => ({ dia, vendido: [0, 0, 0, 0, 0, 450, 900][i]! }),
    );
    servidor.resumen = resumen;
    await abrirCon(servidor, '/resumen', Date.parse('2027-01-03T15:42:00Z'));
    expect(barras()).toEqual({
      dicho:
        'Ventas por día: lunes S/ 0.00, martes S/ 0.00, miércoles S/ 0.00, jueves S/ 0.00, viernes S/ 0.00, sábado S/ 4.50, hoy S/ 9.00',
      altos: [2, 2, 2, 2, 2, 44, 88],
    });
    diceEnOrden(T.barras, 'lun', 'mar', 'mié', 'jue', 'vie', 'sáb', 'hoy');
  });
});

describe('CA-16 · quien no es el dueño', () => {
  it('ve dos cuadros, sin ganancia ni avisos de costo, en los tres periodos', async () => {
    servidor.esVendedor = true;
    await abrir();
    await seLeen('5', 'ventas');
    await seLeen('S/ 24.70', 'en efectivo');
    for (const cual of ['Hoy', '7 días', 'Este mes'] as const) {
      await periodo(cual);
      noDice('ganancia', 'pérdida', 'costo', '—', '14.25', '126.60', '274.32');
      dice('Vendiste', T.productos, T.cuadrar);
    }
    expect(pedidos(servidor)).toEqual([1, 1]);
    await pulsar('Inicio');
    await avanzar(61_000);
    await pulsar('Resumen');
    await avanzar(500);
    expect(pedidos(servidor)).toEqual([1, 2]);
    noDice('ganancia', 'costo');
  });
});

describe('CA-18 · por enviar y sin internet', () => {
  /** Ventas que el servidor no puede guardar todavía: siguen en la cola con internet. */
  function trabadas(cuantas: number) {
    const cola = colaDe(cuantas, GASEOSA, HOY - 120_000);
    for (const { id } of cola) servidor.trabadas.add(id);
    escribirVentasDeLa006({ cola });
  }

  it.each([
    [1, T.porEnviarUna],
    [2, T.porEnviar(2)],
  ])('%i por enviar: lo dice sin sumarlo, y al tocarlo abre «Ventas por enviar»', async (n, texto) => {
    trabadas(n);
    const app = await abrir();
    await avanzar(12_000);
    diceEnOrden('Vendiste', 'S/ 57.50', texto, 'ganancia');
    await seLeen('5', 'ventas');
    await pulsar(/enviar \d ventas?\./);
    expect(app.getPathname()).toBe('/por-enviar');
  });

  it('las de otra bodega no se dicen aquí', async () => {
    unaDe(otraBodega(2), 50);
    await abrir();
    dice('S/ 57.50');
    noDice('enviar');
  });

  it('con cifras y sin internet: quedan, con su aviso', async () => {
    await abrir();
    servidor.cortado = true;
    await volverDelFondo(61);
    diceEnOrden('Vendiste', 'S/ 57.50', T.conCifrasSinInternet, 'ganancia');
    await seLeen('S/ 14.25', 'ganancia');
    noDice(T.probar, T.sinCifrasSinInternet);
    servidor.cortado = false;
    await volverDelFondo(61);
    noDice(T.conCifrasSinInternet);
  });

  it('sin internet ni cifras: «Probar de nuevo», sin periodos ni montos', async () => {
    servidor.cortado = true;
    await abrir();
    dice(T.sinCifrasSinInternet);
    await tocable(T.probar);
    expect(opciones(/^(Hoy|7 días|Este mes)$/)).toEqual([]);
    noDice('Vendiste', T.barras, 'ganancia', 'S/ ');
    servidor.cortado = false;
    // Enseguida: «Probar de nuevo» no espera el minuto.
    await pulsar(T.probar);
    dice('Vendiste', 'S/ 57.50');
  });

  it('mientras llega la primera vez, ni periodos ni «necesitas internet»', async () => {
    servidor.retener('ver_resumen_dueno');
    await abrir();
    await boton('Resumen');
    expect(pedidos(servidor)).toEqual([1, 0]);
    noDice(T.sinCifrasSinInternet, 'Vendiste', 'S/ 0.00');
    expect(botones(/^(Hoy|7 días|Este mes)$/)).toEqual([]);
  });
});

describe('CA-19 · cambia el día con la app abierta', () => {
  it('sin internet, lo de ayer no queda como «Hoy»', async () => {
    irA(Date.parse('2026-12-23T04:59:00Z'));
    await abrirCon(servidor, '/resumen', Date.parse('2026-12-23T04:59:00Z'));
    dice('S/ 57.50');
    servidor.cortado = true;
    jest.setSystemTime(Date.parse('2026-12-23T05:00:10Z'));
    await volverDelFondo(1);
    noDice('S/ 57.50', 'S/ 14.25');
    dice(T.sinCifrasSinInternet);
  });

  it('con internet se pide otra vez al volver a mostrarlo', async () => {
    const antes = Date.parse('2026-12-23T04:59:40Z');
    irA(antes);
    await abrirCon(servidor, '/resumen', antes);
    servidor.resumen = conHoy({ ...NADA, desde: '2026-12-23' }, 0, 0);
    jest.setSystemTime(Date.parse('2026-12-23T05:00:05Z'));
    await act(() => router.push('/ajustes'));
    await avanzar(100);
    await act(() => router.back());
    await avanzar(500);
    dice(T.sinVentasHoy);
    noDice('S/ 57.50');
  });
});
