// «N ventas por revisar» en «Inicio» cuando la cola termina de enviar (022, resultados.md, «Problemas», 1; la regla
// de cuándo se piden es de la 014, valores.md, «En el celular»). Con «Inicio» a la vista y si entró al menos una,
// se piden una vez, sin tocar nada; por reloj, nunca.
import { router } from 'expo-router';
import { act } from 'expo-router/testing-library';

import { avanzar, prepararCelular } from '../acceso/tests/apoyo';
import { AL_DIA, VENCIDA } from '../acceso/tests/plan';
import { abrir, enterarse, T as T_022 } from '../plan/tests/apoyo';
import { cerrarApp } from '../productos/tests/catalogo';
import { noDice } from './tests/anular';
import { colaDe, escribirVentasDeLa006 } from './tests/archivos';
import { TEXTO_014 as T, unaMarcada } from './tests/marcadas';
import { botones, HOY, seLee, venta } from './tests/pantallas';
import { confirmada, GASEOSA, irA, laVenta, llenar, YAPE } from './tests/ventas';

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
  // El servidor marca cada venta que le llega.
  Object.defineProperty(servidor, 'marcadas', {
    get: () =>
      servidor
        .ventas()
        .map(({ id, total }, i) => unaMarcada(i + 1, { id, total }, [{ motivo: 'en_solo_ver' }])),
  });
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const pedidas = () => servidor.de('ver_ventas_marcadas').length;
const CINCO_MINUTOS = 5 * 60_000;

/** «Inicio» abierto con señal y `cuantas` ventas que el servidor todavía no puede recibir. */
async function conCola(cuantas: number, ruta = '/inicio') {
  const cola = colaDe(cuantas, GASEOSA, HOY);
  cola.forEach(({ id }) => servidor.trabadas.add(id));
  escribirVentasDeLa006({ cola });
  servidor.vence(VENCIDA);
  await abrir(servidor, ruta);
  expect(venta().porEnviar).toHaveLength(cuantas);
  noDice('por revisar');
  return cola.map(({ id }) => id);
}

describe('lo que se ve', () => {
  it('se vende sin señal, vence y se conecta: con «Inicio» a la vista el aviso sale solo', async () => {
    servidor.suscripcion = AL_DIA;
    await abrir(servidor);
    const antes = pedidas();
    servidor.cortado = true;
    await enterarse();
    for (let i = 0; i < 3; i += 1) {
      await llenar(laVenta(), [GASEOSA, 1]);
      await confirmada(laVenta(), YAPE);
    }
    servidor.vence(VENCIDA);
    servidor.cortado = false;
    await enterarse();
    expect(servidor.ventas()).toHaveLength(3);
    await seLee(T_022.titulo, T.porRevisar(3));
    expect(botones(T.porRevisar(3))).toHaveLength(1);
    expect(pedidas()).toBe(antes + 1);
  });

  it('también si la app se abrió sin señal, con ventas de antes', async () => {
    escribirVentasDeLa006({ cola: colaDe(3, GASEOSA, HOY) });
    servidor.cortado = true;
    servidor.vence(VENCIDA);
    await abrir(servidor);
    const antes = pedidas();
    servidor.cortado = false;
    await enterarse();
    await seLee(T.porRevisar(3));
    // Una al volver la señal, porque la primera falló, y otra al terminar la cola: a lo más.
    expect(pedidas() - antes).toBeLessThanOrEqual(2);
  });

  it('entra una más tarde: el número cambia solo', async () => {
    const [, segunda] = await conCola(2);
    servidor.trabadas.clear();
    servidor.trabadas.add(segunda!);
    await enterarse();
    await seLee(T.unaPorRevisar);
    servidor.trabadas.clear();
    await enterarse();
    await seLee(T.porRevisar(2));
  });
});

describe('los pedidos que salen', () => {
  it.each([1, 3, 9])('una tanda de %i: uno solo, después de la última', async (cuantas) => {
    await conCola(cuantas);
    const antes = pedidas();
    servidor.trabadas.clear();
    await enterarse();
    expect(servidor.ventas()).toHaveLength(cuantas);
    expect(pedidas()).toBe(antes + 1);
    const orden = servidor.pedidos.map((p) => p.operacion);
    expect(orden.lastIndexOf('ver_ventas_marcadas')).toBeGreaterThan(orden.lastIndexOf('vender'));
    // Y ninguno por reloj.
    await avanzar(CINCO_MINUTOS);
    expect(pedidas()).toBe(antes + 1);
  });

  it('entra una y las otras siguen trabadas: uno, aunque se sigan probando', async () => {
    const [primera] = await conCola(3);
    const antes = pedidas();
    servidor.trabadas.delete(primera!);
    // Dos que fallan terminan el recorrido: su turno puede ser el del siguiente.
    await enterarse();
    await enterarse();
    expect(servidor.ventas()).toHaveLength(1);
    await seLee(T.unaPorRevisar);
    await avanzar(CINCO_MINUTOS);
    expect(venta().porEnviar).toHaveLength(2);
    expect(pedidas()).toBe(antes + 1);
  });

  it('si no entró ninguna, no se pide nada: ni trabadas ni rechazadas', async () => {
    const ids = await conCola(3);
    const antes = pedidas();
    await avanzar(CINCO_MINUTOS);
    ids.forEach((id) => servidor.fueraDeSoloVer.add(id));
    servidor.trabadas.clear();
    await avanzar(CINCO_MINUTOS);
    expect(venta().noAceptadas).toHaveLength(3);
    expect(servidor.ventas()).toEqual([]);
    expect(pedidas()).toBe(antes);
  });

  it('si ese pedido falla, queda lo que se veía, y no se insiste por reloj', async () => {
    const [, segunda] = await conCola(2);
    servidor.trabadas.clear();
    servidor.trabadas.add(segunda!);
    await enterarse();
    await seLee(T.unaPorRevisar);
    const antes = pedidas();
    servidor.responder('ver_ventas_marcadas', 'sin_conexion');
    servidor.trabadas.clear();
    await enterarse();
    expect(servidor.ventas()).toHaveLength(2);
    expect(pedidas()).toBe(antes + 1);
    await avanzar(CINCO_MINUTOS);
    expect(pedidas()).toBe(antes + 1);
    await seLee(T.unaPorRevisar);
  });

  it('a quien no es el dueño, ni se pide ni se dice', async () => {
    servidor.esVendedor = true;
    await conCola(3);
    const antes = pedidas();
    servidor.trabadas.clear();
    await enterarse();
    expect(servidor.ventas()).toHaveLength(3);
    expect(pedidas()).toBe(antes);
    noDice('por revisar');
  });

  /** «Inicio» se acaba de ver, y ahora «Ajustes» está encima. */
  async function irAOtra() {
    await act(() => router.push('/ajustes'));
    await avanzar(500);
  }
  /** Desde que se abrió «Inicio» no pasó el minuto: el límite de siempre no deja pedir. */
  async function volverAInicio() {
    expect(Date.now() - HOY).toBeLessThan(55_000);
    await act(() => router.back());
    await avanzar(500);
  }

  it.each([1, 3])('entran %i con otra pantalla a la vista: se pide al volver, una vez', async (cuantas) => {
    await conCola(cuantas);
    const antes = pedidas();
    await irAOtra();
    servidor.trabadas.clear();
    await enterarse();
    expect(servidor.ventas()).toHaveLength(cuantas);
    expect(pedidas()).toBe(antes);
    await volverAInicio();
    await seLee(cuantas === 1 ? T.unaPorRevisar : T.porRevisar(cuantas));
    expect(pedidas()).toBe(antes + 1);
    // Ya se pidió: ir y volver otra vez no lo repite.
    await irAOtra();
    await volverAInicio();
    expect(pedidas()).toBe(antes + 1);
  });

  it('si con otra pantalla a la vista no entró ninguna, volver antes del minuto no pide', async () => {
    await conCola(3);
    const antes = pedidas();
    await irAOtra();
    await enterarse();
    expect(servidor.ventas()).toEqual([]);
    await volverAInicio();
    expect(pedidas()).toBe(antes);
  });

  it('a quien no es el dueño, tampoco al volver tras entrar una', async () => {
    servidor.esVendedor = true;
    await conCola(1);
    const antes = pedidas();
    await irAOtra();
    servidor.trabadas.clear();
    await enterarse();
    expect(servidor.ventas()).toHaveLength(1);
    await volverAInicio();
    expect(pedidas()).toBe(antes);
    noDice('por revisar');
  });
});
