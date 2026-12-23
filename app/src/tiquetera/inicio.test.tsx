// El aviso de «Inicio» cuando un papel no salió (spec 028, CA-18 y CA-20; plan.md, «Pantallas»,
// «Inicio»; docs/diseno/pantallas/02f-*).
import { router } from 'expo-router';
import { act, screen, waitFor } from 'expo-router/testing-library';

import { abrirApp, avanzar, montosQueSeCortan, tocar } from '../acceso/tests/apoyo';
import { diceEnOrden, noDice } from '../ventas/tests/anular';
import {
  boton,
  botones,
  confirmar,
  irACobrar,
  pulsar,
  seLee,
  vender,
  venta,
} from '../ventas/tests/pantallas';
import { LECHE } from '../ventas/tests/ventas';
import {
  dejarElegida,
  guardarSesion,
  preparar,
  seDice,
  terminar,
  type Todo,
  ventaLista,
} from './tests/pantallas';
import { idDe } from './tests/papeles';
import { laVenta, mandadas, muchoDespues } from './tests/tiquetera';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);
jest.mock('expo', () =>
  jest.requireActual<typeof import('./tests/expo')>('./tests/expo').expoConTiquetera(),
);

let todo: Todo;
beforeEach(async () => {
  todo = preparar();
  await dejarElegida({ siempre: true });
});
afterEach(async () => {
  expect(todo.servidor.violaciones).toEqual([]);
  todo.servidor.cortado = false;
  await terminar(todo);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const AVISO = /^No salió el papel de la venta de /;
const elAviso = (total: string) =>
  new RegExp(`^No salió el papel de la venta de S/\\s${total}\\. Toca para verla\\.$`);

/** La tiquetera contesta, tarde, que no conectó. */
async function noConecto() {
  await act(() => void todo.bluetooth.soltar('no_conecta'));
  await avanzar(500);
}

/** Cobra CO-01 y se va a «Inicio» antes de que la tiquetera conteste. */
async function cobrarYSalir() {
  todo.bluetooth.pasa = 'colgada';
  const app = await ventaLista(todo);
  await pulsar('Ir al inicio');
  expect(app.getPathname()).toBe('/inicio');
  return app;
}

/** La venta de ahora, como la sabe el celular. */
const idDeLaVenta = () => todo.servidor.enviadas()[0]!;

describe('CA-18 · «Inicio» lo dice', () => {
  it('una vez, con el total; y tocarlo abre esa venta', async () => {
    const app = await cobrarYSalir();
    expect(botones(AVISO)).toHaveLength(0);
    await noConecto();
    await boton(elAviso('17\\.00'));
    expect(botones(AVISO)).toHaveLength(1);
    expect(montosQueSeCortan()).toEqual([]);
    const id = idDeLaVenta();
    await pulsar(AVISO);
    await waitFor(() => expect(app.getPathname()).toBe(`/ventas/${id}`));
    await seLee('Cobraste');
    await pulsar('Volver');
    await waitFor(() => expect(app.getPathname()).toBe('/inicio'));
    await muchoDespues();
    expect(botones(AVISO)).toHaveLength(0);
    expect(todo.bluetooth.envios).toHaveLength(1);
  });

  it('va debajo de la nota de conexión', async () => {
    todo.servidor.cortado = true;
    await cobrarYSalir();
    await noConecto();
    await boton(AVISO);
    await seDice('Sin internet');
    diceEnOrden('Sin internet', 'No salió el papel de la venta de');
  });

  it('se va al imprimirla', async () => {
    await cobrarYSalir();
    await noConecto();
    await boton(AVISO);
    todo.bluetooth.pasa = 'contesta';
    const { imprimir } = jest.requireActual<typeof import('./imprimir')>('./imprimir');
    await act(() => void imprimir(idDeLaVenta(), laVenta(1)));
    await avanzar(3000);
    expect(botones(AVISO)).toHaveLength(0);
  });

  it('si el fallo salió con su pantalla abierta, «Inicio» no lo repite', async () => {
    todo.bluetooth.pasa = 'colgada';
    const app = await ventaLista(todo);
    await noConecto();
    await seDice('No se pudo imprimir.');
    await pulsar('Ir al inicio');
    expect(app.getPathname()).toBe('/inicio');
    await muchoDespues();
    expect(botones(AVISO)).toHaveLength(0);
    noDice('No salió el papel');
  });

  it('si su pantalla estaba tapada por otra, el fallo no cuenta como visto', async () => {
    todo.servidor.cortado = true;
    const app = await cobrarYSalir();
    const { id } = venta().porEnviar[0]!;
    await act(() => router.push(`/ventas/${id}`));
    await pulsar('Ver ventas por enviar');
    await waitFor(() => expect(app.getPathname()).toBe('/por-enviar'));
    await noConecto();
    await act(() => router.dismissTo('/inicio'));
    await boton(elAviso('17\\.00'));
  });

  it('con dos sin ver, solo la más nueva', async () => {
    await cobrarYSalir();
    await vender([LECHE, 1]);
    await irACobrar();
    await confirmar();
    await pulsar('Ir al inicio');
    // La segunda esperaba: cae con la primera, sin probar.
    await noConecto();
    await boton(elAviso('4\\.50'));
    expect(botones(AVISO)).toHaveLength(1);
    expect(todo.bluetooth.envios).toHaveLength(1);
    // Al tocarla no sale después la de la anterior.
    await pulsar(elAviso('4\\.50'));
    await pulsar('Volver');
    await avanzar(1000);
    expect(botones(AVISO)).toEqual([]);
  });
});

describe('CA-20 · al salir de la cuenta', () => {
  /** Sale desde «Ajustes» y vuelve a entrar sin que muera el proceso de la app. */
  async function salirYEntrar() {
    await pulsar('Ajustes');
    await tocar('Salir');
    await avanzar(1000);
    await screen.unmount();
    guardarSesion();
    await abrirApp();
    await avanzar(1000);
    await boton('Ajustes');
  }

  it('no queda ningún aviso para quien entre después', async () => {
    await cobrarYSalir();
    await noConecto();
    await boton(AVISO);
    await salirYEntrar();
    expect(botones(AVISO)).toHaveLength(0);
    noDice('No salió el papel');
  });

  it('lo que esperaba para imprimirse se descarta', async () => {
    await cobrarYSalir();
    const { imprimir } = jest.requireActual<typeof import('./imprimir')>('./imprimir');
    await act(() => void imprimir(idDe(2), laVenta(2)));
    await salirYEntrar();
    todo.bluetooth.pasa = 'contesta';
    await act(() => void todo.bluetooth.soltar('enviado'));
    await muchoDespues();
    // Solo salió el que ya estaba en curso: el de «Venta 2» nunca.
    expect(mandadas(todo.bluetooth)).not.toContain('Venta 2');
    expect(todo.bluetooth.envios).toHaveLength(1);
    expect(botones(AVISO)).toHaveLength(0);
  });
});
