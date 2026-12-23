// La fila de impresión (spec 028, CA-13 a CA-16, CA-18, CA-20 y CA-21; plan.md, «Imprimir, por
// dentro»). Con un módulo falso y reloj falso, sin pantallas.
import { act, renderHook } from 'expo-router/testing-library';

import { avanzar, prepararCelular } from '../acceso/tests/apoyo';
import { correr } from '../productos/tests/catalogo';
import { imprimirEn } from './tests/impresora';
import { idDe, laMasLarga, ROSITA } from './tests/papeles';
import {
  type App,
  type Bluetooth,
  crearBluetooth,
  DIRECCION,
  encender,
  FALLAS,
  laVenta,
  mandadas,
  muchoDespues,
  seguir,
  TARDA,
  tocarImprimir,
  yaElegida,
} from './tests/tiquetera';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

/** CO-01 tiene 15 renglones: 1 000 + 15 × 60 de reposo, y 20 000 + 2 reposos de tope. */
const REPOSO = 1900;
const TOPE = 23_800;
/** Lo que demora un papel de CO-01 en la tiquetera falsa, con un poco de sobra. */
const UN_PAPEL = TARDA + REPOSO + 100;

let bluetooth: Bluetooth;
let app: App;
beforeEach(() => {
  jest.useFakeTimers();
  prepararCelular();
  bluetooth = crearBluetooth();
  yaElegida();
  app = encender(bluetooth);
});
afterEach(() => {
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const estados = async () =>
  Object.fromEntries((await app.impresiones()).map(({ id, estado }) => [Number(id.slice(-12)), estado]));

describe('CA-16 · lo que recibe el módulo', () => {
  it('la dirección, el papel entero, 10 segundos de plazo y el reposo de sus renglones', async () => {
    const toque = tocarImprimir(app, 1);
    await avanzar(UN_PAPEL);
    expect(toque.salio).toBe('enviado');
    expect(bluetooth.envios).toMatchObject([
      { direccion: DIRECCION, plazoMs: 10_000, reposoMs: REPOSO },
    ]);
    expect(imprimirEn(32, bluetooth.envios[0]!.bytes)).toHaveLength(15);
  });

  it('CA-4 · uno de 811 renglones reposa 49.66 segundos', async () => {
    void app.imprimir.imprimir(idDe(1), laMasLarga('X'.repeat(60)));
    await correr();
    expect(bluetooth.envios).toMatchObject([{ plazoMs: 10_000, reposoMs: 49_660 }]);
  });

  it('CA-10 · la prueba también va por ahí, y no es una venta', async () => {
    const prueba = seguir(app.imprimir.imprimirPrueba(ROSITA));
    await avanzar(UN_PAPEL);
    expect(prueba.salio).toBe('enviado');
    // 7 renglones: 1 000 + 7 × 60.
    expect(bluetooth.envios).toMatchObject([{ plazoMs: 10_000, reposoMs: 1420 }]);
    expect(imprimirEn(32, bluetooth.envios[0]!.bytes)[1]!.texto.trim()).toBe('Esto es una prueba.');
    await expect(app.impresiones()).resolves.toEqual([]);
  });
});

describe('CA-15 · la fila', () => {
  it('veinte toques seguidos sacan un papel, y todos dan la misma promesa', async () => {
    const toques = Array.from({ length: 20 }, () => tocarImprimir(app, 1));
    await avanzar(TARDA);
    toques.push(tocarImprimir(app, 1));
    expect(new Set(toques.map((toque) => toque.promesa)).size).toBe(1);
    await muchoDespues();
    expect(toques.map((toque) => toque.salio)).toEqual(Array(21).fill('enviado'));
    expect(mandadas(bluetooth)).toEqual(['Venta 1']);
  });

  it('también si la venta espera su turno', async () => {
    tocarImprimir(app, 1);
    const [una, otra] = [tocarImprimir(app, 2), tocarImprimir(app, 2)];
    expect(una.promesa).toBe(otra.promesa);
    await muchoDespues();
    expect(mandadas(bluetooth)).toEqual(['Venta 1', 'Venta 2']);
  });

  it('dos ventas salen una después de otra, en orden', async () => {
    const [una, otra] = [tocarImprimir(app, 1), tocarImprimir(app, 2)];
    await correr();
    expect(mandadas(bluetooth)).toEqual(['Venta 1']);
    await expect(estados()).resolves.toEqual({ 1: 'imprimiendo', 2: 'imprimiendo' });
    await avanzar(UN_PAPEL);
    expect([una.salio, otra.salio]).toEqual(['enviado', 'esperando']);
    expect(mandadas(bluetooth)).toEqual(['Venta 1', 'Venta 2']);
    await expect(estados()).resolves.toEqual({ 1: 'enviado', 2: 'imprimiendo' });
    await avanzar(UN_PAPEL);
    expect(otra.salio).toBe('enviado');
    expect(bluetooth.aLaVez).toBe(1);
  });

  it('la prueba espera a la venta que está saliendo', async () => {
    tocarImprimir(app, 1);
    const prueba = seguir(app.imprimir.imprimirPrueba(ROSITA));
    await correr();
    expect(bluetooth.envios).toHaveLength(1);
    await muchoDespues();
    expect(prueba.salio).toBe('enviado');
    expect(bluetooth.aLaVez).toBe(1);
  });

  it.each(['contesta', ...FALLAS] as const)(
    'terminado uno («%s»), «Imprimir» saca otro igual y entero',
    async (pasa) => {
      bluetooth.pasa = pasa;
      const antes = tocarImprimir(app, 1);
      await avanzar(UN_PAPEL);
      expect(antes.salio).toBe(pasa === 'contesta' ? 'enviado' : pasa);
      bluetooth.pasa = 'contesta';
      const ahora = tocarImprimir(app, 1);
      expect(ahora.promesa).not.toBe(antes.promesa);
      await avanzar(UN_PAPEL);
      expect(ahora.salio).toBe('enviado');
      const [uno, dos] = bluetooth.envios.map((envio) => Buffer.from(envio.bytes).toString('hex'));
      expect(bluetooth.envios).toHaveLength(2);
      expect(dos).toBe(uno);
      expect(imprimirEn(32, bluetooth.envios[1]!.bytes)).toHaveLength(15);
      await expect(estados()).resolves.toEqual({ 1: 'enviado' });
    },
  );
});

describe('CA-14 · si no sale', () => {
  it.each(FALLAS)('«%s» se dice tal cual, y nada se vuelve a imprimir solo', async (falla) => {
    bluetooth.pasa = falla;
    const toque = tocarImprimir(app, 1);
    await avanzar(UN_PAPEL);
    expect(toque.salio).toBe(falla);
    const total = 1700;
    await expect(app.impresiones()).resolves.toEqual([
      { id: idDe(1), total, estado: falla, vista: false },
    ]);
    const mandados = bluetooth.envios.length;
    bluetooth.pasa = 'contesta';
    await muchoDespues();
    expect(bluetooth.envios).toHaveLength(mandados);
    await expect(estados()).resolves.toEqual({ 1: falla });
  });

  it('las que esperaban fallan con ella, sin probar, y ninguna sale tarde', async () => {
    bluetooth.pasa = 'no_conecta';
    const toques = [1, 2, 3].map((n) => tocarImprimir(app, n));
    const prueba = seguir(app.imprimir.imprimirPrueba(ROSITA));
    await avanzar(UN_PAPEL);
    expect([...toques, prueba].map((toque) => toque.salio)).toEqual(Array(4).fill('no_conecta'));
    expect(mandadas(bluetooth)).toEqual(['Venta 1']);
    bluetooth.pasa = 'contesta';
    await muchoDespues();
    expect(mandadas(bluetooth)).toEqual(['Venta 1']);
    // La fila queda libre: otra venta sí sale.
    const nueva = tocarImprimir(app, 4);
    await avanzar(UN_PAPEL);
    expect(nueva.salio).toBe('enviado');
  });

  it.each(['lanza', 'rechaza'] as const)('si el módulo %s, es una falla y la fila sigue', async (pasa) => {
    bluetooth.pasa = pasa;
    const toque = tocarImprimir(app, 1);
    await avanzar(UN_PAPEL);
    expect(FALLAS).toContain(toque.salio);
    await expect(estados()).resolves.toEqual({ 1: toque.salio });
    bluetooth.pasa = 'contesta';
    const otro = tocarImprimir(app, 2);
    await avanzar(UN_PAPEL);
    expect(otro.salio).toBe('enviado');
  });
});

describe('CA-16 · si el módulo no contesta', () => {
  it('se da por cortado a los 20 segundos más dos reposos, no antes', async () => {
    bluetooth.pasa = 'colgada';
    const toque = tocarImprimir(app, 1);
    await avanzar(TOPE - 100);
    expect(toque.salio).toBe('esperando');
    await expect(estados()).resolves.toEqual({ 1: 'imprimiendo' });
    await avanzar(200);
    expect(toque.salio).toBe('se_corto');
    await expect(estados()).resolves.toEqual({ 1: 'se_corto' });
  });

  it('el tope crece con el papel: 20 730 bytes son 41 trozos, 519.32 segundos', async () => {
    bluetooth.pasa = 'colgada';
    const toque = seguir(app.imprimir.imprimir(idDe(1), laMasLarga('X'.repeat(60))));
    await avanzar(519_200);
    expect(toque.salio).toBe('esperando');
    await avanzar(300);
    expect(toque.salio).toBe('se_corto');
  });

  it('la que esperaba cae con ella, y la siguiente que se pide sí sale', async () => {
    bluetooth.pasa = 'colgada';
    tocarImprimir(app, 1);
    const espera = tocarImprimir(app, 2);
    await avanzar(TOPE - 100);
    bluetooth.pasa = 'contesta';
    await avanzar(200);
    expect(espera.salio).toBe('se_corto');
    const despues = tocarImprimir(app, 3);
    await avanzar(UN_PAPEL);
    expect(despues.salio).toBe('enviado');
    expect(mandadas(bluetooth)).toEqual(['Venta 1', 'Venta 3']);
    expect(imprimirEn(32, bluetooth.envios[1]!.bytes)).toHaveLength(15);
  });

  it('si contesta tarde, ya no cambia nada', async () => {
    bluetooth.pasa = 'colgada';
    tocarImprimir(app, 1);
    await avanzar(TOPE + 100);
    bluetooth.pasa = 'contesta';
    const [dos, tres] = [tocarImprimir(app, 2), tocarImprimir(app, 3)];
    await avanzar(TARDA);
    bluetooth.soltar('enviado');
    await correr();
    // La venta 2 sigue saliendo: la 3 no se le adelanta.
    expect(mandadas(bluetooth)).toEqual(['Venta 1', 'Venta 2']);
    await expect(estados()).resolves.toEqual({ 1: 'se_corto', 2: 'imprimiendo', 3: 'imprimiendo' });
    await muchoDespues();
    expect([dos.salio, tres.salio]).toEqual(['enviado', 'enviado']);
    expect(mandadas(bluetooth)).toEqual(['Venta 1', 'Venta 2', 'Venta 3']);
  });
});

describe('CA-13 · «Imprimir siempre al cobrar»', () => {
  const cobrar = (n: number) => app.imprimir.imprimirAlCobrar(idDe(n), laVenta(n));

  it('apagado: no sale nada ni queda ningún aviso', async () => {
    expect(cobrar(1)).toBeUndefined();
    await muchoDespues();
    expect(bluetooth.envios).toEqual([]);
    await expect(app.impresiones()).resolves.toEqual([]);
  });

  it('encendido: un papel por venta', async () => {
    yaElegida({ siempre: true });
    app = encender(bluetooth);
    for (const n of [1, 2, 3]) expect(cobrar(n)).toBeUndefined();
    await muchoDespues();
    expect(mandadas(bluetooth)).toEqual(['Venta 1', 'Venta 2', 'Venta 3']);
    await expect(estados()).resolves.toEqual({ 1: 'enviado', 2: 'enviado', 3: 'enviado' });
  });

  it('CA-20 · si se sale de la cuenta antes de saber cuál es la tiquetera, no sale ni deja aviso', async () => {
    yaElegida({ siempre: true });
    app = encender(bluetooth);
    cobrar(1);
    app.imprimir.olvidarImpresiones();
    await muchoDespues();
    expect(mandadas(bluetooth)).toEqual([]);
    await expect(app.impresiones()).resolves.toEqual([]);
  });

  it('cobrar y tocar «Imprimir» enseguida es un solo papel', async () => {
    yaElegida({ siempre: true });
    app = encender(bluetooth);
    cobrar(1);
    await correr();
    const toque = tocarImprimir(app, 1);
    await muchoDespues();
    expect(toque.salio).toBe('enviado');
    expect(mandadas(bluetooth)).toEqual(['Venta 1']);
  });

  it.each(['lanza', 'rechaza', 'colgada', 'no_conecta'] as const)(
    'con una tiquetera que «%s», cobrar no espera ni lanza',
    async (pasa) => {
      yaElegida({ siempre: true });
      app = encender(bluetooth);
      bluetooth.pasa = pasa;
      for (const n of [1, 2, 3, 4, 5]) expect(cobrar(n)).toBeUndefined();
      await muchoDespues();
      expect(Object.keys(await estados())).toHaveLength(5);
      expect(Object.values(await estados())).not.toContain('enviado');
    },
  );

  it('ataque · cinco cobradas con la tiquetera apagada: ningún papel tardío al prenderla', async () => {
    yaElegida({ siempre: true });
    app = encender(bluetooth);
    bluetooth.pasa = 'no_conecta';
    for (const n of [1, 2, 3, 4, 5]) cobrar(n);
    await avanzar(UN_PAPEL);
    const mandados = bluetooth.envios.length;
    bluetooth.pasa = 'contesta';
    await muchoDespues();
    expect(bluetooth.envios).toHaveLength(mandados);
    expect(new Set(Object.values(await estados()))).toEqual(new Set(['no_conecta']));
  });
});

describe('CA-18 · lo que ven las pantallas', () => {
  it('una pantalla abierta ve cada cambio', async () => {
    const { result } = await renderHook(() => app.imprimir.useImpresiones());
    expect(result.current).toEqual([]);
    await act(() => void tocarImprimir(app, 1));
    expect(result.current).toEqual([{ id: idDe(1), total: 1700, estado: 'imprimiendo', vista: false }]);
    await avanzar(UN_PAPEL);
    expect(result.current).toMatchObject([{ estado: 'enviado', vista: false }]);
    await act(() => app.imprimir.marcarVista(idDe(1)));
    expect(result.current).toMatchObject([{ estado: 'enviado', vista: true }]);
    await act(() => app.imprimir.olvidarImpresiones());
    expect(result.current).toEqual([]);
  });

  it('marcar una como vista no toca a las demás; una que no está, no hace nada', async () => {
    bluetooth.pasa = 'no_conecta';
    [1, 2].forEach((n) => tocarImprimir(app, n));
    await avanzar(UN_PAPEL);
    app.imprimir.marcarVista(idDe(2));
    app.imprimir.marcarVista(idDe(9));
    const vistas = (await app.impresiones()).map(({ id, vista }) => [id, vista]);
    expect(Object.fromEntries(vistas)).toEqual({ [idDe(1)]: false, [idDe(2)]: true });
  });

  it('si se imprime otra vez y vuelve a fallar, hay que verlo de nuevo', async () => {
    bluetooth.pasa = 'no_conecta';
    tocarImprimir(app, 1);
    await avanzar(UN_PAPEL);
    app.imprimir.marcarVista(idDe(1));
    tocarImprimir(app, 1);
    await avanzar(UN_PAPEL);
    await expect(app.impresiones()).resolves.toMatchObject([{ estado: 'no_conecta', vista: false }]);
  });

  it('quedan las 20 últimas', async () => {
    for (let n = 1; n <= 22; n += 1) {
      tocarImprimir(app, n);
      await avanzar(UN_PAPEL);
    }
    const quedan = (await app.impresiones()).map(({ id }) => id).sort();
    expect(quedan).toEqual(Array.from({ length: 20 }, (_, i) => idDe(i + 3)));
  });
});

describe('CA-20 · olvidar', () => {
  it('lo que esperaba no sale, y el papel en curso no deja aviso', async () => {
    const toques = [1, 2, 3].map((n) => tocarImprimir(app, n));
    await correr();
    app.imprimir.olvidarImpresiones();
    await expect(app.impresiones()).resolves.toEqual([]);
    await muchoDespues();
    expect(mandadas(bluetooth)).toEqual(['Venta 1']);
    await expect(app.impresiones()).resolves.toEqual([]);
    // Nadie se queda esperando.
    expect(toques.map((toque) => toque.salio)).not.toContain('esperando');
    expect(toques.map((toque) => toque.salio)).not.toContain('lanzó');
    expect(toques.slice(1).map((toque) => toque.salio)).not.toContain('enviado');
  });

  it('tampoco si el papel en curso falla después', async () => {
    bluetooth.pasa = 'se_corto';
    tocarImprimir(app, 1);
    await correr();
    app.imprimir.olvidarImpresiones();
    await muchoDespues();
    await expect(app.impresiones()).resolves.toEqual([]);
  });

  it('la que se imprime después espera al papel en curso, y sale', async () => {
    [1, 2].forEach((n) => tocarImprimir(app, n));
    await correr();
    app.imprimir.olvidarImpresiones();
    const nueva = tocarImprimir(app, 3);
    await muchoDespues();
    expect(nueva.salio).toBe('enviado');
    expect(mandadas(bluetooth)).toEqual(['Venta 1', 'Venta 3']);
    expect(bluetooth.aLaVez).toBe(1);
    await expect(estados()).resolves.toEqual({ 3: 'enviado' });
  });
});
