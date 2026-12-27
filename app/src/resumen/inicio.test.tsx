// «Hoy vendiste» y «Lo más vendido» en «Inicio» (spec 015: CA-17, CA-18, CA-19 y CA-20; plan.md,
// «Pantallas», «Inicio»; contrato/valores.md, «En el celular»; docs/diseno 02i). Sin cifras, la tarjeta
// de antes se prueba en `ventas/inicio.test.tsx` y sus vecinas, donde el resumen no contesta.
import { act } from 'expo-router/testing-library';

import { avanzar, prepararCelular, tocable, volverDelFondo } from '../acceso/tests/apoyo';
import {
  elMartes,
  conHoy,
  GASEOSA_VENDIDA,
  LECHE_VENDIDA,
  PAPA_VENDIDA,
  QUESO_VENDIDO,
  SALSA_VENDIDA,
  vendidoDe,
} from '../acceso/tests/resumen';
import { cerrarApp } from '../productos/tests/catalogo';
import { dice, diceEnOrden, noDice } from '../ventas/tests/anular';
import { colaDe, escribirVentasDeLa006 } from '../ventas/tests/archivos';
import { lasDelDibujo, otraBodega, rechazada, TEXTO_014, unaDe } from '../ventas/tests/marcadas';
import {
  abrirInicio,
  boton,
  botones,
  cerrar,
  confirmar,
  HOY,
  irACobrar,
  lineas,
  pulsar,
  vender,
  venta,
} from '../ventas/tests/pantallas';
import {
  GASEOSA,
  irA,
  laVenta,
  LECHE,
  llenar,
  TIENDA_POR_KILO,
  VELA,
  YAPE,
} from '../ventas/tests/ventas';
import { altoDeSuCaja, conEtiqueta, pedidos, TEXTO_015 as T } from './tests/apoyo';
import { encima } from '../productos/tests/stock';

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

const abrir = async (lista = TIENDA_POR_KILO) => {
  const app = await abrirInicio(servidor, lista);
  await avanzar(500);
  return app;
};
/** Las que el catálogo tiene, en el orden del servidor para los 7 días. */
const QUESO_MAS = /^Agregar Queso fresco, S\/\s22\.00 el kilo/;
const LECHE_MAS = /^Agregar Leche Gloria 400 g, S\/\s4\.50/;
const PAPA_MAS = /^Agregar Papa amarilla, S\/\s3\.50 el kilo/;

/** Vende una leche sin pasar por las pantallas. */
async function venderUnaLeche() {
  await llenar(laVenta(), [LECHE, 1]);
  await act(() => void laVenta().confirmar(YAPE));
  await avanzar(1000);
}

describe('CA-17 · «Hoy vendiste»', () => {
  it('dice cuánto, con «Ver resumen» y «Ver ventas», y el lector lo oye junto', async () => {
    await abrir();
    diceEnOrden(T.hoyVendiste, 'S/ 57.50', 'Ver resumen', 'Ver ventas', 'Sin código de barras');
    noDice('Última venta', 'Sin contar');
    expect(conEtiqueta((e) => e === 'Hoy vendiste S/ 57.50')).toHaveLength(1);
    expect(botones('Ver resumen')).toHaveLength(1);
    expect(botones('Ver ventas')).toHaveLength(1);
    // Lo mismo que la de «Última venta».
    expect(altoDeSuCaja(encima().getByText(T.hoyVendiste))).toBe(148);
    expect(pedidos(servidor)).toEqual([1, 0]);
  });

  it('«Ver ventas» abre «Ventas» y «Ver resumen», «Resumen»', async () => {
    const app = await abrir();
    await pulsar('Ver ventas');
    expect(app.getPathname()).toBe('/ventas');
    await pulsar('Volver');
    await pulsar('Ver resumen');
    expect(app.getPathname()).toBe('/resumen');
  });

  it('a quien no es el dueño, también, con la ruta de todos', async () => {
    servidor.esVendedor = true;
    await abrir();
    dice(T.hoyVendiste, 'S/ 57.50');
    noDice('ganancia', '14.25', 'costo');
    expect(pedidos(servidor)).toEqual([1, 1]);
  });

  it('sin ventas hoy dice S/ 0.00', async () => {
    servidor.resumen = conHoy({ vendido: 0, ventas: 0, mas_vendidos: [] }, 0, 0);
    await abrir();
    diceEnOrden(T.hoyVendiste, 'S/ 0.00');
  });

  it('mientras llega sale sin monto; a los 3 segundos queda lo de siempre', async () => {
    servidor.retener('ver_resumen_dueno');
    await abrirInicio(servidor, TIENDA_POR_KILO);
    dice(T.hoyVendiste);
    noDice('S/ 57.50', 'Última venta');
    await avanzar(1_500);
    dice(T.hoyVendiste);
    await avanzar(2_000);
    noDice(T.hoyVendiste, 'Ver resumen');
    await tocable('Ver ventas');
  });

  it('a los 3 segundos, con una venta de hoy en este celular, «Última venta»', async () => {
    await abrir();
    await vender([VELA, 1]);
    await irACobrar();
    await confirmar();
    await cerrar();
    servidor.responder('ver_resumen_dueno', 'colgado');
    servidor.resumen = null;
    await abrirInicio(servidor, TIENDA_POR_KILO);
    await avanzar(3_500);
    dice('Última venta · 10:42 a. m.', 'S/ 1.00', 'Ver ventas');
    noDice(T.hoyVendiste);
    expect(pedidos(servidor)[0]).toBeGreaterThan(0);
  });

  it.each([
    ['sin internet para el resumen', () => (servidor.resumen = null)],
    ['con un servidor de antes', () => servidor.responder('ver_resumen_dueno', { status: 404 })],
  ])('%s, queda como hoy', async (_, preparar) => {
    preparar();
    await abrir();
    noDice(T.hoyVendiste, 'Ver resumen', T.masVendido);
    await tocable('Ver ventas');
    // Se pidió, y sin respuesta que sirva «Inicio» no cambia.
    expect(pedidos(servidor)).toEqual([1, 0]);
  });

  it('tras vender se pide sin esperar el minuto y cambia el monto', async () => {
    await abrir();
    servidor.resumen = conHoy({ vendido: 5850, ventas: 6 });
    await vender([VELA, 1]);
    await irACobrar();
    await confirmar();
    await pulsar('Volver al inicio');
    await avanzar(1000);
    expect(servidor.ventas()).toHaveLength(1);
    dice(T.hoyVendiste, 'S/ 58.50');
    noDice('Última venta');
    expect(pedidos(servidor)).toEqual([2, 0]);
  });

  it('con la tarjeta, «Última venta» no vuelve aunque haya una de hoy', async () => {
    await abrir();
    await venderUnaLeche();
    expect(venta().ultima).toBeTruthy();
    dice(T.hoyVendiste);
    noDice('Última venta');
  });

  it('vender no espera al resumen', async () => {
    servidor.responder('ver_resumen_dueno', 'colgado', 'colgado', 'colgado');
    await abrirInicio(servidor, TIENDA_POR_KILO);
    await vender([VELA, 1]);
    await irACobrar();
    await confirmar();
    expect(servidor.ventas()).toHaveLength(1);
    expect(pedidos(servidor)[0]).toBeGreaterThan(0);
  });
});

describe('CA-18 · lo que falta enviar se dice y no se suma', () => {
  it.each([1, 2])('%i por enviar, debajo del monto', async (n) => {
    const cola = colaDe(n, GASEOSA, HOY - 120_000);
    for (const { id } of cola) servidor.trabadas.add(id);
    escribirVentasDeLa006({ cola });
    await abrir();
    await avanzar(12_000);
    diceEnOrden(T.hoyVendiste, 'S/ 57.50', T.sinContar(n), 'Ver resumen');
  });

  it('las de otra bodega y las que no entraron no se cuentan', async () => {
    unaDe(otraBodega(2), 50);
    escribirVentasDeLa006({ cola: [rechazada(8, { hora: HOY - 3_600_000 })] });
    await abrir();
    dice(T.hoyVendiste, 'S/ 57.50');
    noDice('Sin contar');
  });

  it('las ventas por revisar siguen arriba', async () => {
    lasDelDibujo(servidor);
    await abrir();
    diceEnOrden(TEXTO_014.porRevisar(3), T.hoyVendiste, 'S/ 57.50');
  });

  it('sin internet con las cifras ya puestas, quedan', async () => {
    await abrir();
    servidor.cortado = true;
    await volverDelFondo(61);
    dice(T.hoyVendiste, 'S/ 57.50', 'Ver resumen');
  });
});

describe('CA-19 · cambia el día con la app abierta', () => {
  it('lo de ayer no queda como «Hoy vendiste»', async () => {
    irA(Date.parse('2026-12-23T04:59:00Z'));
    await abrirInicio(servidor, TIENDA_POR_KILO, Date.parse('2026-12-23T04:59:00Z'));
    dice('S/ 57.50');
    servidor.cortado = true;
    jest.setSystemTime(Date.parse('2026-12-23T05:00:10Z'));
    await volverDelFondo(1);
    await avanzar(4_000);
    noDice('S/ 57.50');
  });
});

describe('CA-20 · «Lo más vendido»', () => {
  it('los de 7 días, con el precio del catálogo, debajo de la cuadrícula', async () => {
    await abrir();
    diceEnOrden(
      'Sin código de barras', 'Otro monto', T.masVendido, 'Ver todos',
      'Queso fresco', 'S/ 22.00', 'Leche Gloria 400 g', 'S/ 4.50', 'Papa amarilla', 'S/ 3.50',
    );
    for (const nombre of [QUESO_MAS, LECHE_MAS, PAPA_MAS]) expect(botones(nombre)).toHaveLength(1);
    noDice(T.productos);
  });

  it('tocar uno por unidad lo agrega a la venta', async () => {
    await abrir();
    await pulsar(LECHE_MAS);
    expect(lineas()).toEqual([['Leche Gloria 400 g', 1]]);
    await boton(/^Ver venta · S\/\s4\.50$/);
    await pulsar(LECHE_MAS);
    expect(lineas()).toEqual([['Leche Gloria 400 g', 2]]);
  });

  it('uno por kilo abre su hoja', async () => {
    await abrir();
    await pulsar(QUESO_MAS);
    dice('¿Cuántos soles quiere?', 'Agregar a la venta');
    expect(lineas()).toEqual([]);
  });

  it('el precio y el nombre son los del catálogo del celular, no los del resumen', async () => {
    const resumen = elMartes();
    resumen.resumen.de_7_dias.mas_vendidos = [
      vendidoDe(40, 'Leche con nombre de antes', 100, { unidades: 1 }),
    ];
    servidor.resumen = resumen;
    await abrir([{ ...LECHE, precio: 500 }, GASEOSA]);
    await boton(/^Agregar Leche Gloria 400 g, S\/\s5\.00/);
    noDice('de antes');
  });

  it('el que no está en el catálogo no sale', async () => {
    const resumen = elMartes();
    resumen.resumen.de_7_dias.mas_vendidos = [SALSA_VENDIDA, LECHE_VENDIDA(2, 900)];
    servidor.resumen = resumen;
    await abrir();
    dice(T.masVendido, 'Leche Gloria 400 g');
    noDice('Salsa de tomate');
  });

  it.each([
    ['ninguno está en el catálogo', [SALSA_VENDIDA]],
    ['no hay ninguno', []],
  ])('si %s, no hay sección', async (_, mas) => {
    const resumen = elMartes();
    resumen.resumen.de_7_dias.mas_vendidos = mas;
    // Los de hoy y los del mes no cuentan aquí.
    resumen.resumen.de_hoy.mas_vendidos = [GASEOSA_VENDIDA];
    resumen.resumen.del_mes.mas_vendidos = [QUESO_VENDIDO(100, 220), PAPA_VENDIDA(100, 35)];
    servidor.resumen = resumen;
    await abrir();
    dice(T.hoyVendiste);
    noDice(T.masVendido, 'Ver todos');
  });

  it('«Ver todos» abre «Productos»', async () => {
    const app = await abrir();
    await pulsar('Ver todos');
    expect(app.getPathname()).toBe('/productos');
  });

  it('a quien no es el dueño también le sale', async () => {
    servidor.esVendedor = true;
    await abrir();
    dice(T.masVendido);
    await boton(LECHE_MAS);
  });
});
