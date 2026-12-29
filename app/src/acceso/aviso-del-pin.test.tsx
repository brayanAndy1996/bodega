// Dónde sale «Listo. Tu PIN cambió.», o el fallo que llega tarde (spec 021, contrato/valores.md, «Inicio, una
// vez»): en la pantalla a la que se vuelve, sea «Inicio», «Celulares con tu cuenta» o «Ajustes». Una vez, y se
// quita al irse. Lo de «Cambiar mi PIN» por dentro, en `cambiar-pin.test.tsx`.
import { fireEvent, screen } from 'expo-router/testing-library';

import { cerrarApp } from '../productos/tests/catalogo';
import { noDice } from '../ventas/tests/anular';
import { arrancar, boton, pulsar, seLee } from '../ventas/tests/pantallas';
import { irA } from '../ventas/tests/ventas';
import {
  avanzar,
  avisos,
  campo,
  error,
  guardarSesion,
  llenarCambio,
  MENSAJE,
  prepararCelular,
  type Puesta,
} from './tests/apoyo';
import { EL_23, ESTE, REDMI, TRES } from './tests/celulares';
import { preguntando, TEXTO_013 } from './tests/pantallas-celulares';
import { entrarCon, loSacaron, opcionDeCerrar } from './tests/pin-olvidado';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('./tests/apoyo')>('./tests/apoyo').almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('./tests/apoyo')>('./tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  jest.useFakeTimers();
  irA(EL_23);
  servidor = prepararCelular();
  guardarSesion();
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const LISTO = MENSAJE.pinCambiado;
const CAMBIAR = 'Cambiar mi PIN';
type App = { getPathname(): string };

/** Entró cerrando los otros celulares, y toca el botón de ese aviso. */
async function desdeInicio(): Promise<App> {
  servidor.celulares = [ESTE];
  const app = await loSacaron(servidor);
  servidor.celulares = [REDMI];
  await fireEvent.press(await opcionDeCerrar());
  await entrarCon();
  await seLee('Cerramos 1 celular.');
  await pulsar(CAMBIAR);
  return app;
}
/** Por «Ajustes», cerró uno que perdió y toca «Cambiar mi PIN». «Ajustes» queda atrás. */
async function desdeCelulares(): Promise<App> {
  servidor.celulares = TRES;
  const app = await arrancar(EL_23, '/inicio');
  await pulsar('Ajustes');
  await pulsar(new RegExp(`^${TEXTO_013.titulo}`));
  await avanzar(500);
  await preguntando('Redmi 23053RN02A');
  await pulsar(TEXTO_013.si);
  await seLee(TEXTO_013.loPerdiste);
  await pulsar(CAMBIAR);
  return app;
}
async function desdeAjustes(): Promise<App> {
  const app = await arrancar(EL_23, '/inicio');
  await pulsar('Ajustes');
  await pulsar(CAMBIAR);
  return app;
}

const PANTALLAS: [string, string, () => Promise<App>][] = [
  ['Inicio', '/inicio', desdeInicio],
  ['Celulares con tu cuenta', '/celulares', desdeCelulares],
  ['Ajustes', '/ajustes', desdeAjustes],
];

/** Sale a la vista una sola vez, y lo dice el lector de pantalla. */
function loDice(texto: string) {
  expect(screen.getAllByText(texto)).toHaveLength(1);
  expect(avisos().filter((aviso) => aviso.includes(texto))).toHaveLength(1);
}
/** Al irse de donde se dijo se quita, y no sale después en ninguna de las otras. */
async function noVuelve(app: App, texto: string) {
  const seDijoEn = app.getPathname();
  if (seDijoEn === '/celulares') {
    await pulsar('Volver');
    expect(app.getPathname()).toBe('/ajustes');
    noDice(texto);
  }
  if (seDijoEn === '/inicio') {
    await pulsar('Productos');
    noDice(texto);
    await pulsar('Inicio');
  } else await pulsar('Volver');
  expect(app.getPathname()).toBe('/inicio');
  noDice(texto);
  await pulsar('Ajustes');
  noDice(texto);
  await pulsar(new RegExp(`^${TEXTO_013.titulo}`));
  await avanzar(500);
  expect(app.getPathname()).toBe('/celulares');
  noDice(texto);
}

describe.each(PANTALLAS)('de «Cambiar mi PIN» se vuelve a «%s»', (_, ruta, irACambiar) => {
  it('dice «Listo. Tu PIN cambió.» una vez, y no vuelve a salir', async () => {
    const app = await irACambiar();
    await campo('Tu PIN de ahora');
    await llenarCambio();
    await pulsar(CAMBIAR);
    await avanzar(500);
    expect(app.getPathname()).toBe(ruta);
    loDice(LISTO);
    await noVuelve(app, LISTO);
  });

  it.each<[string, Puesta, string]>([
    ['cambió', { status: 204 }, LISTO],
    ['no cambió', error(403, 'pin_actual_errado', MENSAJE.pinActualErrado), MENSAJE.pinActualErrado],
    ['no hubo respuesta', 'sin_conexion', MENSAJE.cambioSinConexion],
  ])('sin esperar la respuesta, y %s: lo dice apenas se sabe', async (__, respuesta, texto) => {
    const soltar = servidor.retener('cambiar_pin');
    const app = await irACambiar();
    await campo('Tu PIN de ahora');
    await llenarCambio();
    await pulsar(CAMBIAR);
    await pulsar('Volver');
    expect(app.getPathname()).toBe(ruta);
    noDice(texto);
    soltar(respuesta);
    await avanzar(500);
    loDice(texto);
    await noVuelve(app, texto);
  });
});

it('si al saberse está en otra pantalla, espera a la primera de las tres que se abra', async () => {
  const soltar = servidor.retener('cambiar_pin');
  const app = await desdeInicio();
  await campo('Tu PIN de ahora');
  await llenarCambio();
  await pulsar(CAMBIAR);
  await pulsar('Volver');
  await pulsar('Productos');
  soltar({ status: 204 });
  await avanzar(500);
  expect(app.getPathname()).toBe('/productos');
  noDice(LISTO);
  await pulsar('Inicio');
  loDice(LISTO);
  await pulsar('Ajustes');
  noDice(LISTO);
});

it('«Inicio» no dice las dos cosas: al volver, «Cerramos…» ya se fue', async () => {
  await desdeInicio();
  await campo('Tu PIN de ahora');
  await llenarCambio();
  await pulsar(CAMBIAR);
  await avanzar(500);
  loDice(LISTO);
  noDice('Cerramos');
  await boton('Ajustes');
});
