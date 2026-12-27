// Avisos que se quedan a la vista cuando ya no son ciertos (spec 014, R1): el de «Salir» en «Ajustes»
// después de que las ventas entraron solas, y el de «Enviar ahora» después de que la app probó sola.
import { avanzar, guardarSesion, prepararCelular } from '../acceso/tests/apoyo';
import { EL_23 } from '../acceso/tests/celulares';
import { cerrarApp } from '../productos/tests/catalogo';
import { noDice } from './tests/anular';
import { escribirVentasDeLa006 } from './tests/archivos';
import { celularCerrado, enIngreso, IDS, SEIS } from './tests/marcadas';
import { arrancar, pulsar, seLee } from './tests/pantallas';
import { TEXTO_007 as T } from './tests/sin-senal';
import { irA, TIENDA } from './tests/ventas';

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
  servidor.productos = TIENDA;
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const HAY_PENDIENTES = 'Hay ventas que todavía no se enviaron.';
const NUBE = 'Tus datos están guardados en internet';

describe('«Ajustes», con el aviso de «Salir» a la vista', () => {
  async function conElAviso() {
    guardarSesion();
    escribirVentasDeLa006({ cola: SEIS.slice(0, 3) });
    IDS.forEach((id) => servidor.trabadas.add(id));
    const app = await arrancar(EL_23, '/ajustes');
    await avanzar(1000);
    await pulsar('Salir');
    await avanzar(5000);
    await seLee('Faltan enviar 3 ventas', HAY_PENDIENTES);
    return app;
  }

  it('entran solas: se va, no dice «Faltan enviar 0 ventas», y «Salir» sale', async () => {
    const app = await conElAviso();
    servidor.trabadas.clear();
    await avanzar(61_000);
    expect(servidor.ventas()).toHaveLength(3);
    await seLee(NUBE);
    noDice(HAY_PENDIENTES, 'Faltan enviar 0 ventas');
    await pulsar('Salir');
    await avanzar(1000);
    expect(app.getPathname()).toBe('/');
  });

  it('entra solo una: sigue, con las que quedan', async () => {
    await conElAviso();
    servidor.trabadas.delete(IDS[0]!);
    await avanzar(61_000);
    await seLee('Faltan enviar 2 ventas', HAY_PENDIENTES);
  });

  it('entran mientras se sale de verdad y «Salir» se corta: queda el aviso de la conexión', async () => {
    const app = await conElAviso();
    const soltar = servidor.retener('salir');
    await pulsar('Salir');
    noDice(HAY_PENDIENTES);
    servidor.trabadas.clear();
    await avanzar(5000);
    soltar('sin_conexion');
    await avanzar(1000);
    expect(app.getPathname()).toBe('/ajustes');
    await seLee('No hay conexión');
    await avanzar(61_000);
    expect(servidor.ventas()).toHaveLength(3);
    await seLee('No hay conexión', NUBE);
  });
});

it('«Ventas por enviar»: con el servidor ya contestando, no pide prender los datos', async () => {
  celularCerrado(servidor);
  servidor.cortado = true;
  await enIngreso(EL_23, '/por-enviar');
  await pulsar('Enviar ahora');
  await seLee(T.todaviaNo);
  IDS.forEach((id) => servidor.trabadas.add(id));
  servidor.cortado = false;
  await avanzar(31_000);
  await seLee(T.trabada, T.noTodas);
  noDice(T.todaviaNo);
});
