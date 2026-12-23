// La tiquetera guardada en el celular (spec 028, CA-9, CA-10 y CA-12; plan.md, «Se guarda»).
import { act, renderHook } from 'expo-router/testing-library';

import { almacen, fallas, prepararCelular, TOKEN } from '../acceso/tests/apoyo';
import { AJENA, correr } from '../productos/tests/catalogo';
import { terminar } from '../ventas/tests/ventas';
import {
  type App,
  type Bluetooth,
  crearBluetooth,
  ELEGIDA,
  encender,
  encenderConSesion,
  laVenta,
  mandadas,
  muchoDespues,
  tocarImprimir,
  yaElegida,
} from './tests/tiquetera';
import { idDe } from './tests/papeles';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let bluetooth: Bluetooth;
beforeEach(() => {
  jest.useFakeTimers();
  prepararCelular();
  bluetooth = crearBluetooth();
});
afterEach(() => {
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const guardada = () => {
  const texto = almacen.get('tiquetera');
  return texto === undefined ? undefined : (JSON.parse(texto) as unknown);
};
const guardar = (app: App, tiquetera: typeof ELEGIDA | null) =>
  terminar(app.elegida.guardarTiquetera(tiquetera));
/** La app se cierra de golpe y se vuelve a abrir. */
function reabrir(app: App) {
  app.matar();
  return encender(bluetooth);
}

const ANCHA = { ...ELEGIDA, nombre: 'POS-80 «ñ» 🖨', ancho: 48, letras: 3, siempre: true } as const;

describe('CA-9 · elegir y quitar', () => {
  it('sin elegir ninguna, no hay', async () => {
    await expect(encender(bluetooth).tiquetera()).resolves.toBeNull();
  });

  it('se guardan sus cinco datos, y cerrar la app los conserva', async () => {
    let app = encender(bluetooth);
    await expect(guardar(app, ANCHA)).resolves.toBe('listo');
    expect(guardada()).toEqual(ANCHA);
    await expect(app.tiquetera()).resolves.toEqual(ANCHA);
    app = reabrir(app);
    await expect(app.tiquetera()).resolves.toEqual(ANCHA);
  });

  it('elegir otra reemplaza a la de antes', async () => {
    const app = encender(bluetooth);
    await guardar(app, ANCHA);
    await expect(guardar(app, ELEGIDA)).resolves.toBe('listo');
    expect(guardada()).toEqual(ELEGIDA);
    await expect(app.tiquetera()).resolves.toEqual(ELEGIDA);
  });

  it('quitarla: ya no hay, tampoco al volver a abrir', async () => {
    yaElegida();
    let app = encender(bluetooth);
    await expect(app.tiquetera()).resolves.toEqual(ELEGIDA);
    await expect(guardar(app, null)).resolves.toBe('listo');
    await expect(app.tiquetera()).resolves.toBeNull();
    app = reabrir(app);
    await expect(app.tiquetera()).resolves.toBeNull();
  });

  it('todas las pantallas abiertas se enteran del cambio', async () => {
    const app = encender(bluetooth);
    const una = await renderHook(() => app.elegida.useTiquetera());
    const otra = await renderHook(() => app.elegida.useTiquetera());
    await correr();
    for (const cual of [ELEGIDA, ANCHA, null]) {
      await act(async () => void (await app.elegida.guardarTiquetera(cual)));
      expect(una.result.current).toEqual(cual);
      expect(otra.result.current).toEqual(cual);
    }
  });

  it('salir de la cuenta y entrar con otra bodega la conserva', async () => {
    yaElegida({ siempre: true });
    const app = await encenderConSesion(bluetooth);
    await expect(terminar(app.sesion.olvidarSesion(TOKEN))).resolves.toBe('borrada');
    expect(almacen.has('sesion')).toBe(false);
    await expect(app.tiquetera()).resolves.toEqual({ ...ELEGIDA, siempre: true });
    app.matar();
    const otra = await encenderConSesion(bluetooth, AJENA);
    await expect(otra.tiquetera()).resolves.toEqual({ ...ELEGIDA, siempre: true });
  });
});

describe('CA-9 · si el celular no puede', () => {
  it('guardarla dice «fallo», y sigue la que estaba', async () => {
    yaElegida();
    const app = encender(bluetooth);
    await expect(app.tiquetera()).resolves.toEqual(ELEGIDA);
    fallas.guardar.add('tiquetera');
    await expect(guardar(app, ANCHA)).resolves.toBe('fallo');
    await expect(app.tiquetera()).resolves.toEqual(ELEGIDA);
    fallas.guardar.clear();
    await expect(guardar(app, ANCHA)).resolves.toBe('listo');
    await expect(app.tiquetera()).resolves.toEqual(ANCHA);
  });

  it('quitarla dice «fallo», y sigue la que estaba', async () => {
    yaElegida();
    const app = encender(bluetooth);
    await expect(app.tiquetera()).resolves.toEqual(ELEGIDA);
    fallas.guardar.add('tiquetera');
    fallas.borrar.add('tiquetera');
    await expect(guardar(app, null)).resolves.toBe('fallo');
    await expect(app.tiquetera()).resolves.toEqual(ELEGIDA);
  });

  it('leerla: como si no hubiera, y la app sigue', async () => {
    yaElegida();
    fallas.leer.add('tiquetera');
    const app = encender(bluetooth);
    await expect(app.tiquetera()).resolves.toBeNull();
    expect(tocarImprimir(app, 1).salio).toBe('esperando');
    await correr();
    expect(bluetooth.envios).toEqual([]);
  });
});

describe('ataque · la tiquetera guardada con datos rotos', () => {
  const sin = (campo: keyof typeof ELEGIDA) => {
    const rota: Partial<typeof ELEGIDA> = { ...ELEGIDA };
    delete rota[campo];
    return JSON.stringify(rota);
  };
  const con = (cambios: object) => JSON.stringify({ ...ELEGIDA, ...cambios });

  it.each([
    ...['', 'no es json', '{"direccion":', 'null', '[]', '{}', '"hola"', '5'],
    ...(['direccion', 'nombre', 'ancho', 'letras', 'siempre'] as const).map(sin),
    ...[con({ ancho: 40 }), con({ ancho: '32' }), con({ letras: 0 }), con({ letras: 4 })],
    ...[con({ direccion: 5 }), con({ nombre: null }), con({ siempre: 'si' })],
  ])('%s: como si no hubiera, y se puede elegir otra', async (texto) => {
    almacen.set('tiquetera', texto);
    const app = encender(bluetooth);
    await expect(app.tiquetera()).resolves.toBeNull();
    const toque = tocarImprimir(app, 1);
    app.imprimir.imprimirAlCobrar(idDe(2), laVenta(2));
    await correr();
    expect(bluetooth.envios).toEqual([]);
    expect(['enviado', 'lanzó']).not.toContain(toque.salio);
    await expect(guardar(app, ELEGIDA)).resolves.toBe('listo');
    await expect(app.tiquetera()).resolves.toEqual(ELEGIDA);
  });
});

describe('CA-12 · sin el módulo, como en Expo Go', () => {
  it('no hay módulo ni tiquetera, aunque una esté guardada; y no se borra', async () => {
    yaElegida({ siempre: true });
    const app = encender(null);
    expect(app.nativo.nativo).toBeNull();
    await expect(app.tiquetera()).resolves.toBeNull();
    expect(guardada()).toEqual({ ...ELEGIDA, siempre: true });
  });

  it('nada lanza ni deja un aviso al cobrar', async () => {
    yaElegida({ siempre: true });
    const app = encender(null);
    expect(app.imprimir.imprimirAlCobrar(idDe(1), laVenta(1))).toBeUndefined();
    await muchoDespues();
    await expect(app.impresiones()).resolves.toEqual([]);
    const toque = tocarImprimir(app, 2);
    await muchoDespues();
    expect(['enviado', 'lanzó']).not.toContain(toque.salio);
  });

  it('con el módulo, `nativo` es el de la tiquetera', () => {
    expect(encender(bluetooth).nativo.nativo).toBe(bluetooth.modulo);
  });
});

it('CA-10 · con otras letras y otro ancho, así sale el siguiente papel', async () => {
  yaElegida();
  const app = encender(bluetooth);
  await guardar(app, { ...ELEGIDA, ancho: 48, letras: 3 });
  tocarImprimir(app, 1);
  await muchoDespues();
  expect(mandadas(bluetooth)).toEqual(['Venta 1']);
  const [{ bytes }] = bluetooth.envios as [Bluetooth['envios'][number]];
  expect(Math.max(...bytes)).toBeLessThanOrEqual(0x7e);
  expect([...bytes.slice(-4)]).toEqual([0x1d, 0x56, 0x42, 0x00]);
});
