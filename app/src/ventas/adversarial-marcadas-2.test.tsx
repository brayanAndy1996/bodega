// Segunda ronda del ataque a «Ventas por revisar» (spec 014, A1): lo que revisa un toque cuando la lista
// cambia, y los pedidos al volver la señal.
import { avanzar, error, guardarSesion, MENSAJE, prepararCelular, volverDelFondo } from '../acceso/tests/apoyo';
import { EL_23 } from '../acceso/tests/celulares';
import { cerrarApp } from '../productos/tests/catalogo';
import { toqueSeco } from './tests/anular';
import { lasDelDibujo, TEXTO_014 as T, unaMarcada } from './tests/marcadas';
import { arrancar, boton, botones, leido, seLee } from './tests/pantallas';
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

const YA_REVISE = /^Ya (la revisé|revisé las)/;
const pedidas = () => servidor.de('ver_ventas_marcadas').length;
const abrir = async (ruta = '/marcadas') => {
  const app = await arrancar(EL_23, ruta);
  await avanzar(500);
  return app;
};
/** Llega esa con la lista a la vista: la app vuelve del fondo y la pide. */
async function llega(n: number) {
  servidor.marcadas = [...servidor.marcadas, unaMarcada(n, { total: n * 110 })];
  const soltar = servidor.retener('ver_ventas_marcadas');
  await volverDelFondo(70);
  soltar('normal');
  await avanzar(1);
}

it('dos toques con pausa sobre un botón que cambia de nombre: la que llegó en medio sigue nueva', async () => {
  lasDelDibujo(servidor);
  await abrir();
  await avanzar(5000);
  await llega(9);
  await seLee(T.yaRevise(4));
  await toqueSeco(await boton(YA_REVISE));
  await avanzar(300);
  // Ya contestó: el mismo botón dice «Ya la revisé», y el segundo toque cae encima.
  await seLee(T.yaLaRevise);
  await toqueSeco(await boton(YA_REVISE));
  await avanzar(300);
  expect(servidor.revisiones()).toEqual([4, 4]);
  await seLee(T.nuevas, 'S/ 9.90', T.yaLaRevise);
});

it('la primera llega con la pantalla vacía y el dedo baja enseguida: sigue nueva', async () => {
  await abrir();
  await seLee(T.ninguna);
  await avanzar(5000);
  await llega(9);
  await toqueSeco(await boton(YA_REVISE));
  await avanzar(500);
  expect(servidor.revisadasHasta).toBe(0);
  await seLee(T.nuevas, T.yaLaRevise);
});

it('falla la revisión de tres, llega la cuarta y repite al instante: se revisan tres', async () => {
  lasDelDibujo(servidor);
  await abrir();
  servidor.responder('revisar_ventas_marcadas', 'sin_conexion');
  await toqueSeco(await boton(YA_REVISE));
  await avanzar(1000);
  await llega(9);
  expect(leido()).toContain('Toca «Ya revisé las 4» otra vez.');
  await toqueSeco(await boton(YA_REVISE));
  await avanzar(500);
  expect(servidor.revisadasHasta).toBe(4);
  await seLee(T.yaLaRevise);
  expect(leido()).not.toContain('No hay conexión');
});

it('la lista de después de revisar se pierde: la que no vio no se da por revisada al repetir', async () => {
  lasDelDibujo(servidor);
  await abrir();
  servidor.marcadas = [...servidor.marcadas, unaMarcada(9, { total: 990 })];
  servidor.responder('ver_ventas_marcadas', 'sin_conexion');
  await toqueSeco(await boton(YA_REVISE));
  await avanzar(500);
  for (const uno of botones(YA_REVISE)) await toqueSeco(uno);
  await avanzar(500);
  expect(servidor.revisadasHasta).toBe(4);
  await avanzar(31_000);
  await seLee(T.nuevas, 'S/ 9.90', T.yaLaRevise);
});

it.each(['/inicio', '/ventas', '/marcadas'])(
  '%s, con la señal que va y viene: un pedido por cada vuelta, y ninguno más si el servidor no puede',
  async (ruta) => {
    lasDelDibujo(servidor);
    servidor.cortado = true;
    await abrir(ruta);
    for (let vez = 0; vez < 4; vez += 1) {
      const antes = pedidas();
      servidor.responder(
        'ver_ventas_marcadas',
        error(503, 'no_disponible', MENSAJE.noDisponible),
      );
      servidor.cortado = false;
      await avanzar(20_000);
      servidor.cortado = true;
      await avanzar(61_000);
      expect(pedidas() - antes).toBeLessThanOrEqual(3);
    }
    servidor.sinRespuestasPuestas();
    servidor.cortado = false;
    await avanzar(61_000);
    await seLee(ruta === '/ventas' ? '3 nuevas' : ruta === '/inicio' ? T.porRevisar(3) : T.yaRevise(3));
    const quieto = pedidas();
    await avanzar(5 * 60_000);
    expect(pedidas()).toBe(quieto);
  },
);
