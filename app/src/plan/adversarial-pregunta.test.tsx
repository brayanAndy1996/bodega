// Ataques a la pregunta por «Solo ver» que va aparte mientras se envía la cola (spec 022, C1): que la
// bajada quede colgada, que mueva el stock, la conexión o el permiso, que pida sin parar, o que una pantalla
// crea que ya llegó la lista. Lo que tarda en enterarse está en `adversarial-solo-ver.test.tsx`.
import type { Producto } from '@mi-bodega/cliente';

import { avanzar, error, MENSAJE, prepararCelular, type Puesta, uuid } from '../acceso/tests/apoyo';
import { AL_DIA, VENCIDA } from '../acceso/tests/plan';
import { cerrarApp, correr } from '../productos/tests/catalogo';
import { unProducto } from '../productos/tests/datos';
import { LUNES } from '../productos/tests/conexion';
import { noDice } from '../ventas/tests/anular';
import { colaDe, escribirVentasDeLa006, filasDeCola } from '../ventas/tests/archivos';
import {
  escanear,
  HOY,
  irAEscanear,
  leido,
  lineas,
  vender,
  vibraciones,
} from '../ventas/tests/pantallas';
import { encenderEntera, type Proceso } from '../ventas/tests/proceso';
import { GASEOSA, irA, LECHE, TIENDA } from '../ventas/tests/ventas';
import { abrir, enterarse, estaEnSoloVer } from './tests/apoyo';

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
  irA(LUNES);
  servidor = prepararCelular();
  servidor.productos = TIENDA;
});
afterEach(() => {
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

/** Una señal en que cada venta demora 2 segundos. */
function ventasLentas() {
  const simulado = globalThis.fetch;
  globalThis.fetch = (async (entrada: RequestInfo | URL, opciones?: RequestInit) => {
    const pedido = new Request(entrada, opciones);
    if (pedido.method === 'PUT' && /\/v1\/ventas\/[^/]+$/.test(pedido.url)) {
      await new Promise<void>((listo) => setTimeout(listo, 2000));
    }
    return simulado(pedido);
  });
}

describe('con cincuenta ventas saliendo', () => {
  let app: Proceso;
  afterEach(async () => {
    await correr();
    app.matar();
  });
  const catalogo = () => app.catalogo.verCatalogo();
  const pedidasLaLista = () => servidor.de('listar_productos').length;
  const enCola = () => filasDeCola().length;

  /** Ya bajó la lista una vez, y ahora la bajada espera a las cincuenta. */
  async function enviando() {
    app = await encenderEntera();
    expect(catalogo().completo).toBe(true);
    app.matar();
    escribirVentasDeLa006({ cola: colaDe(50, GASEOSA, LUNES) });
    ventasLentas();
    app = await encenderEntera();
    await avanzar(5000);
    expect(enCola()).toBeGreaterThan(40);
    servidor.pedidos.length = 0;
  }

  it.each<[string, Puesta]>([
    ['no llega', 'sin_conexion'],
    ['nadie la contesta', 'colgado'],
    ['da 503', error(503, 'no_disponible', MENSAJE.noDisponible)],
    ['no se entiende', { status: 200, cuerpo: { productos: 'nada' } }],
  ])('si la pregunta %s, la bajada termina igual, con todo al día', async (_, respuesta) => {
    await enviando();
    servidor.responder('listar_productos', respuesta);
    void app.catalogo.actualizarCatalogo();
    await avanzar(120_000);
    expect(enCola()).toBe(0);
    expect(servidor.ventas()).toHaveLength(50);
    expect(catalogo()).toMatchObject({ bajando: false, fallo: null, soloVer: false });
    expect(catalogo().productos.find((p) => p.id === GASEOSA.id)?.stock).toBe(
      servidor.producto(GASEOSA.id).stock,
    );
    // El último contacto es de hace menos de una vuelta del reloj, y la lista se bajó entera.
    const { conexion } = catalogo();
    expect(Date.now() - conexion!.contacto).toBeLessThan(31_000);
    expect(Date.now() - conexion!.lista!).toBeLessThan(31_000);
  });

  it('si nada contesta, el contacto no se mueve: los 3 días se cuentan desde la última respuesta', async () => {
    await enviando();
    await avanzar(31_000);
    servidor.cortado = true;
    const { contacto } = catalogo().conexion!;
    void app.catalogo.actualizarCatalogo();
    await avanzar(40_000);
    expect(catalogo().fallo).toEqual({ estado: 'sin_conexion' });
    expect(catalogo().bajando).toBe(false);
    expect(catalogo().conexion!.contacto).toBeLessThanOrEqual(contacto + 5000);
    const tras = catalogo().conexion!.contacto;
    await avanzar(300_000);
    expect(catalogo().conexion!.contacto).toBe(tras);
  });

  it('un 401 a la pregunta cierra la sesión y no pierde ni repite ninguna venta', async () => {
    await enviando();
    servidor.cerrarEste('Este celular se cerró.');
    void app.catalogo.actualizarCatalogo();
    await avanzar(1000);
    expect(catalogo()).toMatchObject({
      bajando: false,
      productos: [],
      fallo: { codigo: 'sesion_cerrada' },
    });
    await avanzar(120_000);
    const entraron = servidor.ventas().map((v) => v.id);
    expect(new Set(entraron).size).toBe(entraron.length);
    expect(entraron.length + enCola()).toBe(50);
  });

  it('lo que trae la pregunta no toca los productos ni desde dónde se sigue', async () => {
    await enviando();
    const antes = catalogo().productos.find((p) => p.id === LECHE.id)!;
    const cambiada = servidor.otroCelular({ id: LECHE.id, precio: 999 });
    void app.catalogo.actualizarCatalogo();
    await avanzar(1000);
    expect(catalogo().productos.find((p) => p.id === LECHE.id)).toEqual(antes);
    await avanzar(150_000);
    expect(catalogo().productos.find((p) => p.id === LECHE.id)).toMatchObject({
      precio: 999,
      version: cambiada.version,
    });
  });

  it('un 403 al anotar no pide la lista sin parar, y cada venta no pide otra', async () => {
    await enviando();
    servidor.vence(VENCIDA);
    // Cinco toques seguidos en «Guardar».
    for (let i = 0; i < 5; i += 1) {
      void app.clientes.guardarNuevo(uuid(700 + i), { nombre: 'Clienta inventada', celular: null });
      await avanzar(200);
    }
    expect(servidor.de('crear_cliente').length).toBeGreaterThan(0);
    expect(estaEnSoloVer(catalogo())).toBe(true);
    expect(pedidasLaLista()).toBeLessThanOrEqual(10);
    servidor.pedidos.length = 0;
    await avanzar(60_000);
    expect(servidor.de('vender').length).toBeGreaterThan(20);
    expect(pedidasLaLista()).toBeLessThanOrEqual(3);
  });
});

it.each(Array.from({ length: 12 }, (_, i) => i + 1))(
  'semilla %i: con la señal, el plan y los toques al azar, al calmarse todo queda como en el servidor',
  async (semilla) => {
    let s = semilla * 7919 + 1;
    const al = (hasta: number) => {
      s = (Math.imul(s, 1103515245) + 12345) & 0x7fffffff;
      return (s >> 8) % hasta;
    };
    let app = await encenderEntera();
    app.matar();
    escribirVentasDeLa006({ cola: colaDe(25, GASEOSA, LUNES) });
    ventasLentas();
    app = await encenderEntera();
    const malas: Puesta[] = [
      'sin_conexion',
      'se_pierde',
      'colgado',
      error(503, 'no_disponible', MENSAJE.noDisponible),
    ];
    for (let paso = 0; paso < 25; paso += 1) {
      const que = al(7);
      if (que === 0) servidor.vence(VENCIDA);
      if (que === 1) servidor.activan(AL_DIA);
      if (que === 2) servidor.responder('listar_productos', malas[al(4)]!);
      if (que === 3) servidor.responder(al(2) ? 'listar_clientes' : 'vender', malas[al(4)]!);
      if (que === 4) servidor.otroCelularVende(GASEOSA.id, 1);
      if (que >= 5) void app.catalogo.actualizarCatalogo();
      await avanzar(100 + al(6000));
    }
    servidor.sinRespuestasPuestas();
    const vencida = al(2) === 1;
    if (vencida) servidor.vence(VENCIDA);
    else servidor.activan(AL_DIA);
    await avanzar(31_000);
    expect(estaEnSoloVer(app.catalogo.verCatalogo())).toBe(vencida);
    for (let i = 0; i < 5; i += 1) await avanzar(31_000);
    const { productos, bajando, fallo } = app.catalogo.verCatalogo();
    const faltan = filasDeCola().length;
    const stock = productos.find((p) => p.id === GASEOSA.id)?.stock;
    app.matar();
    expect({ bajando, fallo, faltan, stock }).toEqual({
      bajando: false,
      fallo: null,
      faltan: 0,
      stock: servidor.producto(GASEOSA.id).stock,
    });
  },
);

it('«Probar de nuevo» mientras bajan los clientes: no contesta «todavía» sin haber preguntado', async () => {
  servidor.vence(VENCIDA);
  const app = await encenderEntera();
  const soltar = servidor.retener('listar_clientes');
  void app.catalogo.actualizarCatalogo();
  await correr();
  servidor.activan(AL_DIA);
  servidor.pedidos.length = 0;
  let termino = false;
  void app.catalogo.actualizarCatalogo().then(() => {
    termino = true;
  });
  await avanzar(1000);
  const quedo = { termino, soloVer: estaEnSoloVer(app.catalogo.verCatalogo()) };
  soltar('normal');
  await avanzar(31_000);
  const despues = estaEnSoloVer(app.catalogo.verCatalogo());
  app.matar();
  expect(despues).toBe(false);
  expect(quedo).not.toEqual({ termino: true, soloVer: true });
});

describe('en «Escanear», con una venta a medias en «Solo ver»', () => {
  const NUEVO: Producto = unProducto(70, { nombre: 'Galleta de otro celular', precio: 120 });
  const NO_ESTA = 'No está en tus productos';
  afterEach(cerrarApp);

  async function escaneando() {
    irA(HOY);
    await abrir(servidor);
    await vender([LECHE, 1]);
    servidor.vence(VENCIDA);
    await enterarse();
    await irAEscanear();
  }

  it('uno que otro celular acaba de crear entra a la primera, sin decir antes que no está', async () => {
    const vibro = vibraciones();
    await escaneando();
    servidor.otroCelular(NUEVO);
    vibro();
    await escanear(NUEVO);
    await avanzar(500);
    expect(lineas()).toEqual([
      [LECHE.nombre, 1],
      [NUEVO.nombre, 1],
    ]);
    expect(vibro()).toEqual(['entró']);
  });

  it('con la cola saliendo, no dice que el producto no está si todavía no bajó', async () => {
    irA(HOY);
    escribirVentasDeLa006({ cola: colaDe(20, GASEOSA, HOY) });
    ventasLentas();
    await escaneando();
    servidor.pedidos.length = 0;
    await avanzar(1000);
    expect(filasDeCola().length).toBeGreaterThan(0);
    servidor.otroCelular(NUEVO);
    await escanear(NUEVO);
    await avanzar(1000);
    const alEscanear = leido();
    await avanzar(60_000);
    // Al terminar la cola entra solo.
    expect(lineas()).toContainEqual([NUEVO.nombre, 1]);
    expect(alEscanear).not.toContain(NO_ESTA);
    noDice(NO_ESTA);
  });
});
