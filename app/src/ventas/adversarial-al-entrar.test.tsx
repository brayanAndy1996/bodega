// Ataques al aviso «N ventas por revisar» que sale solo cuando la cola termina de enviar (spec 022, C2;
// contrato/valores.md, «En el celular»): respuestas viejas que llegan tarde, otra cuenta, la sesión cerrada,
// envíos seguidos, otra pantalla encima y la app en segundo plano. Lo de siempre, en
// `marcadas-al-entrar.test.tsx`.
import { router } from 'expo-router';
import { act } from 'expo-router/testing-library';

import {
  almacen,
  avanzar,
  cambiarEstado,
  error,
  prepararCelular,
  type Puesta,
  volverDelFondo,
} from '../acceso/tests/apoyo';
import { VENCIDA } from '../acceso/tests/plan';
import { abrir, enterarse } from '../plan/tests/apoyo';
import { AJENA, cerrarApp, correr } from '../productos/tests/catalogo';
import { hayBoton, noDice } from './tests/anular';
import { colaDe, escribirVentasDeLa006 } from './tests/archivos';
import { TEXTO_014 as T, unaMarcada } from './tests/marcadas';
import { HOY, pulsar, seLee, venta } from './tests/pantallas';
import { confirmada, GASEOSA, irA, laVenta, YAPE } from './tests/ventas';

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
const NADA: Puesta = { status: 200, cuerpo: { ventas: [], nuevas: 0, hasta: 0, hay_mas: false } };

/** «Inicio» con señal y esas ventas, que el servidor todavía no puede recibir. */
async function conCola(cuantas: number) {
  const cola = colaDe(cuantas, GASEOSA, HOY);
  cola.forEach(({ id }) => servidor.trabadas.add(id));
  escribirVentasDeLa006({ cola });
  servidor.vence(VENCIDA);
  const app = await abrir(servidor);
  return { app, ids: cola.map(({ id }) => id) };
}
const ir = async (ruta: '/ajustes' | '/marcadas' | '/ventas') => {
  await act(() => router.push(ruta));
  await avanzar(500);
};
const volver = async () => {
  await act(() => router.back());
  await avanzar(500);
};
const entranTodas = async () => {
  servidor.trabadas.clear();
  await enterarse();
};
/** Una venta más con señal. */
async function unaMas(monto: number) {
  laVenta().guardarOtroMonto(`m${monto}`, monto as never);
  return confirmada(laVenta(), YAPE);
}

describe('un dato viejo no pisa al nuevo', () => {
  it('el pedido que ya estaba en camino al terminar la cola llega después: se descarta', async () => {
    const soltar = servidor.retener('ver_ventas_marcadas');
    await conCola(3);
    await entranTodas();
    await seLee(T.porRevisar(3));
    soltar(NADA);
    await avanzar(1000);
    await seLee(T.porRevisar(3));
    expect(pedidas()).toBe(2);
  });

  it('dos envíos seguidos, y la respuesta del primero llega la última', async () => {
    const { ids } = await conCola(2);
    servidor.trabadas.clear();
    servidor.trabadas.add(ids[1]!);
    const soltar = servidor.retener('ver_ventas_marcadas');
    const vieja = { status: 200, cuerpo: { ...(NADA as { cuerpo: object }).cuerpo } };
    await enterarse();
    expect(servidor.ventas()).toHaveLength(1);
    await entranTodas();
    await seLee(T.porRevisar(2));
    soltar(vieja);
    await avanzar(1000);
    await seLee(T.porRevisar(2));
  });

  it('revisar mientras entran otras: al volver a «Inicio» quedan solo las nuevas', async () => {
    const { ids } = await conCola(3);
    servidor.trabadas.clear();
    servidor.trabadas.add(ids[2]!);
    await enterarse();
    await seLee(T.porRevisar(2));
    await ir('/marcadas');
    await avanzar(1500);
    const soltar = servidor.retener('revisar_ventas_marcadas');
    await pulsar(T.yaRevise(2));
    // Entra la tercera, se vuelve a «Inicio» y recién ahí contesta la revisión.
    await entranTodas();
    await volver();
    await seLee(T.porRevisar(3));
    soltar('normal');
    await avanzar(1000);
    await seLee(T.unaPorRevisar);
    expect(servidor.revisiones()).toEqual([2]);
  });
});

describe('otra cuenta o la sesión cerrada', () => {
  it('entra otra bodega mientras se pide: no ve el aviso de la anterior, y pide con su token', async () => {
    await conCola(3);
    const soltar = servidor.retener('ver_ventas_marcadas');
    await entranTodas();
    expect(servidor.ventas()).toHaveLength(3);
    const suyas = servidor.de('ver_ventas_marcadas').length;
    almacen.set('sesion', JSON.stringify(AJENA));
    servidor.responder('ver_ventas_marcadas', NADA, NADA, NADA);
    await act(() => void laVenta().abrirVentas(AJENA));
    await correr();
    soltar('normal');
    await avanzar(1000);
    noDice('por revisar');
    const despues = servidor.de('ver_ventas_marcadas').slice(suyas);
    expect(despues.length).toBeGreaterThan(0);
    expect(despues.length).toBeLessThanOrEqual(2);
    for (const { autorizacion } of despues) expect(autorizacion).toBe(`Bearer ${AJENA.token}`);
  });

  it('cambia de cuenta con la venta en camino: lo que entró con la anterior no hace pedir a la nueva', async () => {
    await conCola(1);
    servidor.trabadas.clear();
    const soltar = servidor.retener('vender');
    await enterarse();
    almacen.set('sesion', JSON.stringify(AJENA));
    servidor.responder('ver_ventas_marcadas', NADA);
    await act(() => void laVenta().abrirVentas(AJENA));
    await correr();
    const antes = pedidas();
    soltar('normal');
    await avanzar(5000);
    expect(servidor.ventas()).toHaveLength(1);
    expect(pedidas()).toBe(antes);
    noDice('por revisar');
  });

  it('un 401 a ese pedido lleva a «Ingreso», y no se insiste', async () => {
    const { app } = await conCola(2);
    servidor.responder(
      'ver_ventas_marcadas',
      error(401, 'sesion_cerrada', 'Motivo inventado 7043.'),
    );
    await entranTodas();
    await avanzar(1000);
    expect(app.getPathname()).toBe('/ingreso');
    const antes = pedidas();
    await avanzar(300_000);
    expect(pedidas()).toBe(antes);
  });

  it('un 403 a ese pedido se lleva el aviso, y ni volver ni otra venta lo piden otra vez', async () => {
    const { ids } = await conCola(2);
    servidor.trabadas.clear();
    servidor.trabadas.add(ids[1]!);
    await enterarse();
    await seLee(T.unaPorRevisar);
    servidor.esVendedor = true;
    await entranTodas();
    noDice('por revisar');
    const antes = pedidas();
    servidor.activan(servidor.suscripcion);
    await enterarse();
    await unaMas(100);
    await avanzar(1000);
    await ir('/ajustes');
    await volver();
    await volverDelFondo(300);
    expect(pedidas()).toBe(antes);
  });
});

describe('cuántos pedidos salen', () => {
  it('veinte ventas sueltas con señal: a lo más uno por venta, el número queda bien y después ninguno', async () => {
    servidor.vence(VENCIDA);
    await abrir(servidor);
    servidor.activan(servidor.suscripcion);
    await enterarse();
    const antes = pedidas();
    for (let i = 1; i <= 20; i += 1) await unaMas(i);
    await avanzar(1000);
    expect(servidor.ventas()).toHaveLength(20);
    await seLee(T.porRevisar(20));
    expect(pedidas() - antes).toBeLessThanOrEqual(20);
    const tras = pedidas();
    await avanzar(300_000);
    expect(pedidas()).toBe(tras);
  });

  it('con «Ventas» y «Ventas por revisar» abiertas encima de «Inicio»: ninguno de más, y al volver el número está bien', async () => {
    await conCola(3);
    await ir('/ventas');
    await ir('/marcadas');
    const antes = pedidas();
    await entranTodas();
    expect(servidor.ventas()).toHaveLength(3);
    expect(pedidas() - antes).toBeLessThanOrEqual(1);
    await volver();
    await volver();
    await seLee(T.porRevisar(3));
    expect(pedidas() - antes).toBeLessThanOrEqual(2);
    expect(hayBoton(T.porRevisar(3))).toBe(true);
  });

  it('si la cola termina con la app en segundo plano, el aviso está al volver', async () => {
    await conCola(3);
    const antes = pedidas();
    servidor.trabadas.clear();
    const soltar = servidor.retener('vender');
    await avanzar(30_000);
    await cambiarEstado('background');
    soltar('normal');
    await avanzar(2000);
    await cambiarEstado('active');
    await avanzar(1000);
    expect(servidor.ventas()).toHaveLength(3);
    await seLee(T.porRevisar(3));
    expect(pedidas() - antes).toBeLessThanOrEqual(2);
  });
});

it.each(Array.from({ length: 10 }, (_, i) => i + 1))(
  'semilla %i: con envíos, pantallas, señal y revisiones al azar, «Inicio» termina con el número del servidor',
  async (semilla) => {
    let s = semilla * 7919 + 1;
    const al = (hasta: number) => {
      s = (Math.imul(s, 1103515245) + 12345) & 0x7fffffff;
      return (s >> 8) % hasta;
    };
    const { ids } = await conCola(8);
    let encima = false;
    const antes = pedidas();
    for (let paso = 0; paso < 25; paso += 1) {
      const que = al(7);
      if (que === 0) servidor.trabadas.delete(ids[al(8)]!);
      if (que === 1) servidor.responder('ver_ventas_marcadas', 'normal', 'normal');
      if (que === 2) servidor.cortado = !servidor.cortado;
      if (que === 3) {
        await (encima ? volver() : ir('/ajustes'));
        encima = !encima;
      }
      if (que === 4) servidor.revisadasHasta = servidor.ventas().length;
      if (que === 5) await volverDelFondo(1 + al(90));
      if (que === 6) servidor.trabadas.delete(ids[paso % 8]!);
      await avanzar(500 + al(20_000));
    }
    servidor.cortado = false;
    servidor.sinRespuestasPuestas();
    if (encima) await volver();
    await entranTodas();
    // Pudo revisarlas en otro celular: eso se sabe con el siguiente pedido.
    await volverDelFondo(61);
    expect(venta().porEnviar).toEqual([]);
    const nuevas = servidor.ventas().length - servidor.revisadasHasta;
    if (nuevas === 0) noDice('por revisar');
    else await seLee(nuevas === 1 ? T.unaPorRevisar : T.porRevisar(nuevas));
    expect(pedidas() - antes).toBeLessThan(50);
  },
);
