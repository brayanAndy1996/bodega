// El permiso de Bluetooth (spec 028, CA-11; plan.md, «Contratos»: `pedirPermiso`).
import { CONECTAR, preparar, type Todo } from './tests/pantallas';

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

const pedirPermiso = () =>
  jest.requireActual<typeof import('./nativo')>('./nativo').pedirPermiso();

afterEach(() => {
  jest.useRealTimers();
  jest.restoreAllMocks();
});

describe.each([
  ['Android 12', 31],
  ['Android 16', 36],
])('CA-11 · en %s', (_, version) => {
  let todo: Todo;
  beforeEach(() => {
    todo = preparar(version);
  });

  it.each([
    ['granted', 'si'],
    ['denied', 'no'],
    ['never_ask_again', 'nunca'],
  ] as const)('pide solo el de conectar; con «%s» contesta «%s»', async (respuesta, dice) => {
    todo.celular.respuesta = respuesta;
    await expect(pedirPermiso()).resolves.toBe(dice);
    expect(todo.celular.pedidos()).toEqual([CONECTAR]);
  });
});

describe('CA-11 · en Android 11 o menos', () => {
  it.each([30, 26])('en la versión %i no pide nada y contesta «si»', async (version) => {
    const todo = preparar(version);
    todo.celular.respuesta = 'denied';
    await expect(pedirPermiso()).resolves.toBe('si');
    expect(todo.celular.pedidos()).toEqual([]);
  });
});
