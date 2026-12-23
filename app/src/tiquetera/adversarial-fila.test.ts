// Ataques a la fila de impresión (spec 028, A1; escritos sin leer la implementación): que imprimir
// cambie, repita, demore o mezcle una venta.
import { avanzar, prepararCelular } from '../acceso/tests/apoyo';
import { correr } from '../productos/tests/catalogo';
import { imprimirEn } from './tests/impresora';
import { CO_01, idDe } from './tests/papeles';
import {
  type App,
  type Bluetooth,
  crearBluetooth,
  ELEGIDA,
  encender,
  laVenta,
  mandadas,
  muchoDespues,
  seguir,
  TARDA,
  tocarImprimir,
  yaElegida,
} from './tests/tiquetera';

jest.mock(
  'expo-secure-store',
  () =>
    jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
      .almacenSeguro,
);
jest.mock(
  'expo-crypto',
  () => jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

const UN_PAPEL = TARDA + 1900 + 100;
let bluetooth: Bluetooth;
let app: App;
beforeEach(() => {
  jest.useFakeTimers();
  prepararCelular();
  bluetooth = crearBluetooth();
  yaElegida({ siempre: true });
  app = encender(bluetooth);
});
afterEach(() => {
  jest.useRealTimers();
  jest.restoreAllMocks();
});
const estados = async () =>
  Object.fromEntries(
    (await app.impresiones()).map(({ id, estado }) => [Number(id.slice(-12)), estado]),
  );

it('cambiar de tiquetera con papeles en la fila: cada papel sale con el ancho de la que lo recibe', async () => {
  const OTRA = 'AA:BB:CC:DD:EE:FF';
  const toques = [1, 2, 3].map((n) => tocarImprimir(app, n));
  await correr();
  await app.elegida.guardarTiquetera({
    ...ELEGIDA,
    direccion: OTRA,
    ancho: 48,
    letras: 3,
  });
  toques.push(tocarImprimir(app, 4));
  await muchoDespues();
  expect(toques.map(({ salio }) => salio)).not.toContain('esperando');
  expect(new Set(mandadas(bluetooth)).size).toBe(bluetooth.envios.length);
  for (const { direccion, bytes } of bluetooth.envios) {
    expect(() => imprimirEn(direccion === OTRA ? 48 : 32, bytes)).not.toThrow();
  }
  expect(bluetooth.envios.at(-1)).toMatchObject({ direccion: OTRA });
});

it('quitar la tiquetera con papeles en la fila: nadie queda esperando ni sale nada mucho después', async () => {
  const toques = [1, 2].map((n) => tocarImprimir(app, n));
  await correr();
  await app.elegida.guardarTiquetera(null);
  toques.push(tocarImprimir(app, 3));
  await muchoDespues();
  expect(toques.map(({ salio }) => salio)).not.toContain('esperando');
  expect(toques[2]!.salio).toBe('olvidada');
  expect(mandadas(bluetooth)).not.toContain('Venta 3');
  expect(Object.values(await estados())).not.toContain('imprimiendo');
});

it('salir y volver a entrar a mitad del papel: el papel viejo no contesta por el nuevo de la misma venta', async () => {
  bluetooth.pasa = 'colgada';
  tocarImprimir(app, 1);
  await correr();
  app.imprimir.olvidarImpresiones();
  bluetooth.pasa = 'contesta';
  const nuevo = tocarImprimir(app, 1);
  await correr();
  expect(bluetooth.envios).toHaveLength(1);
  bluetooth.soltar('enviado');
  await correr();
  // El nuevo recién empieza: todavía no se puede decir que salió.
  expect(bluetooth.envios).toHaveLength(2);
  expect(nuevo.salio).toBe('esperando');
  await expect(estados()).resolves.toEqual({ 1: 'imprimiendo' });
  await avanzar(UN_PAPEL);
  expect(nuevo.salio).toBe('enviado');
});

it.each(['', 'Enviado', 'cualquiera', '__proto__'])(
  'si el módulo contesta %p, no se da por enviado y la fila sigue',
  async (raro) => {
    const suModulo = { ...bluetooth.modulo };
    bluetooth.modulo.enviar = () => Promise.resolve(raro);
    const toque = tocarImprimir(app, 1);
    await avanzar(UN_PAPEL);
    expect(toque.salio).not.toMatch(/^(enviado|esperando|lanzó)$/);
    expect(Object.values(await estados())).not.toContain('imprimiendo');
    Object.assign(bluetooth.modulo, suModulo);
    const otro = tocarImprimir(app, 2);
    await avanzar(UN_PAPEL);
    expect(otro.salio).toBe('enviado');
  },
);

it.each([
  ['adelanta un año', 365 * 86_400_000],
  ['atrasa un año', -365 * 86_400_000],
])('cambiar el reloj a mitad del papel (%s) no lo corta ni lo repite', async (_, salto) => {
  const toques = [1, 2].map((n) => tocarImprimir(app, n));
  await avanzar(TARDA);
  jest.setSystemTime(Date.now() + salto);
  await avanzar(2 * UN_PAPEL);
  expect(toques.map(({ salio }) => salio)).toEqual(['enviado', 'enviado']);
  expect(mandadas(bluetooth)).toEqual(['Venta 1', 'Venta 2']);
});

it('una venta que no se puede escribir no tumba el cobro ni traba la fila', async () => {
  const rotas = [
    { ...laVenta(1), hora: NaN },
    { ...laVenta(1), hora: 9e15 },
    { ...laVenta(1), lineas: null as never },
  ];
  for (const [i, rota] of rotas.entries()) {
    expect(() => app.imprimir.imprimirAlCobrar(idDe(i + 1), rota)).not.toThrow();
    let toque!: ReturnType<typeof seguir>;
    expect(() => (toque = seguir(app.imprimir.imprimir(idDe(i + 11), rota)))).not.toThrow();
    await muchoDespues();
    expect(toque.salio).not.toMatch(/esperando|lanzó/);
  }
  const sana = tocarImprimir(app, 9);
  await avanzar(UN_PAPEL);
  expect(sana.salio).toBe('enviado');
  expect(Object.values(await estados())).not.toContain('imprimiendo');
});

it('30 en la fila: ninguna se pierde por el tope de avisos, ni un segundo toque la repite', async () => {
  const todas = Array.from({ length: 30 }, (_, i) => i + 1);
  todas.forEach((n) => tocarImprimir(app, n));
  await avanzar(25 * UN_PAPEL);
  expect((await estados())[30]).toBe('imprimiendo');
  tocarImprimir(app, 30);
  await muchoDespues();
  expect(mandadas(bluetooth)).toEqual(todas.map((n) => `Venta ${n}`));
  expect(bluetooth.aLaVez).toBe(1);
});

// ---------------------------------------------------------------- después de leer el código

/**
 * El módulo de Android, con sus propios plazos: conecta, manda trozos de 512 bytes y reposa. Cada
 * paso tarda menos de los 10 segundos que tiene, así que nunca se da por vencido.
 */
function lento({ conectar, trozo }: { conectar: number; trozo: number }) {
  const papeles: { desde: number; hasta: number }[] = [];
  bluetooth.modulo.enviar = (_direccion, bytes, plazoMs, reposoMs) => {
    expect(Math.max(conectar, trozo)).toBeLessThan(plazoMs);
    const tarda = conectar + Math.ceil(bytes.length / 512) * trozo + reposoMs;
    papeles.push({ desde: Date.now(), hasta: Date.now() + tarda });
    return new Promise((listo) => setTimeout(() => listo('enviado'), tarda));
  };
  return papeles;
}
/** La venta `n` con esos productos. */
const deProductos = (n: number, cuantos: number) => ({
  ...laVenta(n),
  lineas: Array.from({ length: cuantos }, () => CO_01.lineas[0]!),
});

it.each([
  ['8 productos', 8, { conectar: 9000, trozo: 8000 }],
  ['60 productos', 60, { conectar: 3000, trozo: 6000 }],
])(
  'un papel de %s que el módulo sigue mandando dentro de sus plazos no se da por cortado, ni sale otro encima',
  async (_, cuantos, tarda) => {
    const papeles = lento(tarda);
    const pedir = () => seguir(app.imprimir.imprimir(idDe(1), deProductos(1, cuantos)));
    const toque = pedir();
    while (toque.salio === 'esperando') await avanzar(500);
    // Lo que hace la persona si lee «Se cortó a la mitad. Al imprimir otra vez sale completo».
    if (toque.salio === 'se_corto') pedir();
    await correr();
    const encima = papeles.some(({ desde }, i) => i > 0 && desde < papeles[i - 1]!.hasta);
    expect({ salio: toque.salio, papeles: papeles.length, encima }).toEqual({
      salio: 'enviado',
      papeles: 1,
      encima: false,
    });
  },
);
