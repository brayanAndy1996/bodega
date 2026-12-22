// RNF-04 · 500 ventas con la app muriendo en 40 puntos al azar (spec 007, CA-18). Sin pantallas:
// ventas y catálogo en procesos que se cierran de golpe. El azar tiene semilla fija, así que
// siempre son los mismos cortes. Puede pasar desde antes de la 007: el envío ya era de la 006.
import { prepararCelular } from '../acceso/tests/apoyo';
import { correr } from '../productos/tests/catalogo';
import { falla } from '../tests/expo-sqlite';
import { encenderEntera, type Proceso } from './tests/proceso';
import { GASEOSA, irA, llenar, terminar, YAPE } from './tests/ventas';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

const VENTAS = 500;
const CORTES = 40;
const SEMILLA = 20_261_222;
const MOMENTOS = ['guardar', 'enviar', 'recibir', 'borrar'] as const;
type Momento = (typeof MOMENTOS)[number];

/** Azar repetible, de 0 a 1. */
const azar = (semilla: number) => () => {
  semilla = (semilla * 1_103_515_245 + 12_345) % 2_147_483_648;
  return semilla / 2_147_483_648;
};

/** En qué ventas muere la app, y cuándo: diez de cada momento, en desorden. */
function repartir(sale: () => number): Map<number, Momento> {
  const cortes = new Map<number, Momento>();
  while (cortes.size < CORTES) {
    const venta = 1 + Math.floor(sale() * VENTAS);
    if (!cortes.has(venta)) cortes.set(venta, MOMENTOS[cortes.size % MOMENTOS.length]!);
  }
  return cortes;
}

let servidor: ReturnType<typeof prepararCelular>;
let app: Proceso;
beforeEach(() => {
  jest.useFakeTimers();
  irA(Date.parse('2026-12-22T15:42:00Z'));
  servidor = prepararCelular();
  servidor.productos = [{ ...GASEOSA, stock: 600 }];
});
afterEach(() => {
  falla.tras = null;
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const ver = () => app.ventas.verVentas();
const enCola = () => ver().porEnviar.map((v) => v.id);
/** Las ventas que existen: las que tiene el servidor y las que el celular guarda para enviar. */
const existen = () => new Set([...servidor.ventas().map((v) => v.id), ...enCola()]);

async function confirmar() {
  const confirmando = app.ventas.confirmar(YAPE);
  await terminar(confirmando);
}

it('CA-18 · llegan las 500 exactas, por S/ 1500.00, y el stock baja 500', async () => {
  const sale = azar(SEMILLA);
  const cortes = repartir(sale);
  const muertes: Record<Momento, number> = { guardar: 0, enviar: 0, recibir: 0, borrar: 0 };
  /** Muertes que dejaron la venta a medias, o alguna por enviar. */
  let conAlgo = 0;
  app = await encenderEntera();

  /** Confirma la venta a medias y la app muere en ese momento. */
  async function morir(momento: Momento) {
    muertes[momento] += 1;
    if (momento === 'guardar') {
      falla.tras = Math.floor(sale() * 10);
      await confirmar();
      await correr();
      app.matar();
    } else {
      // Para que el pedido salga, aunque hasta aquí no hubiera señal.
      servidor.cortado = false;
      const soltar = servidor.retener('vender');
      await confirmar();
      await terminar(app.ventas.enviarPendientes());
      if (momento === 'borrar') {
        // La respuesta llega, y muere antes de terminar de borrar la venta del celular.
        falla.tras = Math.floor(sale() * 3);
        soltar('normal');
        await correr();
        app.matar();
      } else {
        app.matar();
        // `recibir`: el servidor la guardó y el celular no lo supo. `enviar`: no llegó.
        soltar(momento === 'recibir' ? 'se_pierde' : 'sin_conexion');
        await correr();
      }
    }
    falla.tras = null;
    // Se vuelve a abrir, a veces sin señal.
    servidor.cortado = sale() < 0.5;
    app = await encenderEntera();
    if (ver().lineas.length + enCola().length > 0) conAlgo += 1;
  }

  for (let n = 1; n <= VENTAS; n += 1) {
    if (sale() < 0.05) servidor.cortado = !servidor.cortado;
    await llenar(app.ventas, [GASEOSA, 1]);
    const momento = cortes.get(n);
    if (momento) await morir(momento);
    else await confirmar();
    // Ya estaba guardada a medias: o sigue así, y la persona la confirma, o ya se confirmó.
    if (existen().size < n && ver().lineas.length > 0) await confirmar();
    if (existen().size !== n || ver().lineas.length > 0) {
      throw new Error(`Tras la venta ${n} (${momento ?? 'sin corte'}) hay ${existen().size}`);
    }
  }

  servidor.cortado = false;
  for (let i = 0; i < 50 && enCola().length > 0; i += 1) {
    await terminar(app.ventas.enviarPendientes());
  }
  expect(muertes).toEqual({ guardar: 10, enviar: 10, recibir: 10, borrar: 10 });
  expect(conAlgo).toBeGreaterThanOrEqual(10);
  // Alguna se envió más de una vez, y el servidor la guardó una sola.
  expect(servidor.enviadas().length).toBeGreaterThan(VENTAS + 10);

  const ventas = servidor.ventas();
  expect(ventas).toHaveLength(VENTAS);
  expect(new Set(ventas.map((v) => v.id)).size).toBe(VENTAS);
  expect(ventas.reduce((suma, v) => suma + v.total, 0)).toBe(150_000);
  expect(servidor.producto(GASEOSA.id).stock).toBe(100);
  expect(ver()).toMatchObject({ lineas: [], porEnviar: [], noAceptadas: [], ilegible: false });
  // Y nada vuelve a salir.
  const pedidas = servidor.enviadas().length;
  await correr();
  app.matar();
  app = await encenderEntera();
  expect(servidor.enviadas()).toHaveLength(pedidas);
  app.matar();
}, 60_000);
