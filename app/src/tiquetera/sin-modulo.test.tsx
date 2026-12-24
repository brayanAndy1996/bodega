// Sin el módulo, como en Expo Go o en la web (spec 028, CA-12).
import { waitFor } from 'expo-router/testing-library';

import { nombresTocables } from '../acceso/tests/apoyo';
import { noDice, nombresEnOrden, toqueSeco } from '../ventas/tests/anular';
import { arrancar, botones, HOY, pulsar, seLee } from '../ventas/tests/pantallas';
import {
  guardarSesion,
  irATiquetera,
  preparar,
  seDice,
  terminar,
  TEXTO,
  type Todo,
  ventaLista,
} from './tests/pantallas';
import { muchoDespues, yaElegida } from './tests/tiquetera';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);
jest.mock('expo', () =>
  jest.requireActual<typeof import('./tests/expo')>('./tests/expo').expoConTiquetera(false),
);

let todo: Todo;
beforeEach(() => {
  todo = preparar();
  // Una quedó guardada de cuando la app sí imprimía. Solo en el almacén: aquí no se puede elegir.
  yaElegida({ siempre: true });
});
afterEach(async () => {
  expect(todo.servidor.violaciones).toEqual([]);
  expect(todo.bluetooth.envios).toHaveLength(0);
  await terminar(todo);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

describe('CA-12 · sin el módulo', () => {
  it('«Tiquetera» dice que esta app no imprime, y nada más', async () => {
    await irATiquetera(todo);
    await seDice(TEXTO.sinModulo, TEXTO.sinModuloDetalle);
    noDice(TEXTO.paso1, TEXTO.cual, TEXTO.ancho, 'Impresora 58', 'ticket');
    expect([...new Set(nombresTocables())]).toEqual(['Volver']);
    expect(todo.celular.pedidos()).toEqual([]);
  });

  it('en Ajustes la fila sigue y no nombra ninguna', async () => {
    guardarSesion();
    const app = await arrancar(HOY);
    await pulsar('Ajustes');
    await seDice(TEXTO.conecta);
    noDice('papel angosto');
    await pulsar('Tiquetera');
    await waitFor(() => expect(app.getPathname()).toBe('/tiquetera'));
    await seDice(TEXTO.sinModulo);
  });

  /** El botón grande; el otro «Volver» es la flecha de arriba. */
  async function volverConElDeAbajo() {
    await seDice(TEXTO.sinModulo);
    await toqueSeco(botones('Volver').at(-1)!);
    await muchoDespues();
  }

  it('«Volver» regresa a Ajustes', async () => {
    guardarSesion();
    const app = await arrancar(HOY);
    await pulsar('Ajustes');
    await pulsar('Tiquetera');
    await volverConElDeAbajo();
    expect(app.getPathname()).toBe('/ajustes');
  });

  it('CA-22 · abierta por un enlace, «Volver» va a «Inicio»', async () => {
    const app = await irATiquetera(todo);
    await volverConElDeAbajo();
    expect(app.getPathname()).toBe('/inicio');
  });

  it('se vende igual y «Venta lista» no tiene «Imprimir»', async () => {
    await ventaLista(todo);
    await seLee('Venta registrada');
    await muchoDespues();
    // 012: WhatsApp no depende del módulo de la tiquetera.
    expect(nombresEnOrden()).toEqual(['Nueva venta', 'Enviar detalle por WhatsApp', 'Volver al inicio', 'Anular venta']);
    noDice(TEXTO.imprimiendo, TEXTO.noSePudo);
    expect(todo.servidor.ventas()).toHaveLength(1);
  });

  it('y «Venta» tampoco', async () => {
    const app = await ventaLista(todo);
    await pulsar('Volver al inicio');
    await pulsar(/^Última venta/);
    await seLee('Ventas');
    await pulsar(/10:42/);
    await seLee('Cobraste');
    expect(app.getPathname()).toMatch(/^\/ventas\//);
    expect(botones('Imprimir')).toHaveLength(0);
    expect(nombresEnOrden()).toEqual(['Volver', 'Enviar detalle por WhatsApp', 'Anular venta']);
  });
});
