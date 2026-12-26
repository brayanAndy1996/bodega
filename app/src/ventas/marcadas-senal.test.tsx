// Las ventas por revisar al volver la señal, el toque sobre una lista que acaba de cambiar y el aviso de un
// fallo, en las pantallas (spec 014, CA-11, CA-21 y CA-23; contrato/valores.md, «La pantalla y sus avisos»,
// «Lo que revisa un toque» y «En el celular»). Lo demás, en `marcadas-pantalla.test.tsx`; el toque, con más
// tiempos, en `useMarcadas.test.ts`.
import { router } from 'expo-router';
import { act } from 'expo-router/testing-library';

import { avanzar, guardarSesion, prepararCelular, volverDelFondo } from '../acceso/tests/apoyo';
import { EL_23 } from '../acceso/tests/celulares';
import { cerrarApp } from '../productos/tests/catalogo';
import { diceEnOrden, noDice, toqueSeco } from './tests/anular';
import { lasDelDibujo, TEXTO_014 as T, unaMarcada } from './tests/marcadas';
import { arrancar, boton, botones, pulsar, seLee } from './tests/pantallas';
import { irA, TIENDA_POR_KILO } from './tests/ventas';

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
  irA(EL_23);
  servidor = prepararCelular();
  servidor.productos = TIENDA_POR_KILO;
  guardarSesion();
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const abrir = async (ruta = '/marcadas') => {
  const app = await arrancar(EL_23, ruta);
  await avanzar(500);
  return app;
};
const ir = async (como: () => void) => {
  await act(como);
  await avanzar(500);
};
const pedidas = () => servidor.de('ver_ventas_marcadas').length;
const YA_REVISE = /^Ya (la revisé|revisé las)/;
const llegaOtra = () => {
  servidor.marcadas = [...servidor.marcadas, unaMarcada(9, { total: 990 })];
};

/** Las tres pantallas y lo que dicen con tres nuevas. */
const TRES: [string, string][] = [
  ['/inicio', T.porRevisar(3)],
  ['/ventas', '3 nuevas'],
  ['/marcadas', T.yaRevise(3)],
];

describe('al volver la señal', () => {
  it.each(TRES)('%s, abierta sin señal: se piden enseguida, una vez', async (ruta, dice) => {
    lasDelDibujo(servidor);
    servidor.cortado = true;
    await abrir(ruta);
    noDice(dice);
    const antes = pedidas();
    await avanzar(10_000);
    servidor.cortado = false;
    // Menos de un minuto desde el que falló: volver la señal no espera ese minuto.
    await avanzar(31_000);
    await seLee(dice);
    expect(pedidas()).toBe(antes + 1);
    await avanzar(5 * 60_000);
    expect(pedidas()).toBe(antes + 1);
  });

  it.each(TRES)('%s, sin señal mucho rato: mientras tanto no se insiste', async (ruta) => {
    servidor.cortado = true;
    await abrir(ruta);
    const antes = pedidas();
    await avanzar(5 * 60_000);
    expect(pedidas()).toBe(antes);
  });

  it.each(TRES)('%s, si el último pedido salió bien, no se piden otra vez', async (ruta, dice) => {
    lasDelDibujo(servidor);
    await abrir(ruta);
    await seLee(dice);
    const antes = pedidas();
    servidor.cortado = true;
    await avanzar(61_000);
    servidor.cortado = false;
    await avanzar(61_000);
    await seLee(dice);
    expect(pedidas()).toBe(antes);
  });

  it.each(['/inicio', '/ventas'])('a un vendedor, en %s, una sola vez y sin decir nada', async (ruta) => {
    lasDelDibujo(servidor);
    servidor.esVendedor = true;
    servidor.cortado = true;
    await abrir(ruta);
    const antes = pedidas();
    for (let vez = 0; vez < 2; vez += 1) {
      servidor.cortado = false;
      await avanzar(61_000);
      expect(pedidas()).toBe(antes + 1);
      servidor.cortado = true;
      await avanzar(61_000);
    }
    noDice('por revisar', '3 nuevas', 'revisaste');
  });

  it('con otra pantalla a la vista no se piden; al regresar a «Inicio», sí', async () => {
    lasDelDibujo(servidor);
    servidor.cortado = true;
    await abrir('/inicio');
    await ir(() => router.push('/ajustes'));
    const antes = pedidas();
    servidor.cortado = false;
    await avanzar(61_000);
    expect(pedidas()).toBe(antes);
    await ir(() => router.back());
    await seLee(T.porRevisar(3));
    expect(pedidas()).toBe(antes + 1);
  });
});

describe('CA-11 · llega la cuarta con tres a la vista', () => {
  /** Vuelve a la app, y la lista nueva acaba de aparecer. */
  async function cambia() {
    lasDelDibujo(servidor);
    await abrir();
    await seLee(T.yaRevise(3));
    llegaOtra();
    const soltar = servidor.retener('ver_ventas_marcadas');
    await volverDelFondo(70);
    await seLee(T.yaRevise(3));
    soltar('normal');
    await avanzar(1);
    await boton(T.yaRevise(4));
  }

  it('el dedo baja 0.9 segundos después: se revisan tres y queda «1 nueva»', async () => {
    await cambia();
    await avanzar(899);
    await toqueSeco(await boton(T.yaRevise(4)));
    await avanzar(500);
    expect(servidor.revisiones()).toEqual([4]);
    await seLee(T.nuevas, 'S/ 9.90', T.yaLaRevise);
    diceEnOrden(T.nuevas, 'S/ 9.90', T.revisadas, 'S/ 17.00');
    await ir(() => router.push('/ventas'));
    await seLee('1 nueva');
    noDice('1 nuevas');
  });

  it('un segundo después: se revisan las cuatro', async () => {
    await cambia();
    await avanzar(1000);
    await toqueSeco(await boton(T.yaRevise(4)));
    await avanzar(500);
    expect(servidor.revisiones()).toEqual([9]);
    expect(botones(YA_REVISE)).toEqual([]);
  });
});

describe('CA-23 · sin respuesta, el aviso nombra el botón como está ahora', () => {
  it('con una', async () => {
    servidor.marcadas = [unaMarcada(1)];
    await abrir();
    servidor.responder('revisar_ventas_marcadas', 'sin_conexion');
    await pulsar(T.yaLaRevise);
    await seLee(T.sinRespuestaUna, T.yaLaRevise);
  });

  it('con tres; si después llega otra, con cuatro, y tocarlo las revisa', async () => {
    lasDelDibujo(servidor);
    await abrir();
    servidor.responder('revisar_ventas_marcadas', 'sin_conexion');
    await pulsar(YA_REVISE);
    await seLee(T.sinRespuesta, T.yaRevise(3));
    llegaOtra();
    await volverDelFondo(70);
    await seLee(T.yaRevise(4), T.sinRespuestaCuatro);
    noDice(T.sinRespuesta);
    await avanzar(1000);
    await pulsar(YA_REVISE);
    await avanzar(500);
    expect(servidor.revisiones()).toEqual([4, 9]);
    noDice('No hay conexión');
    expect(botones(YA_REVISE)).toEqual([]);
  });
});
