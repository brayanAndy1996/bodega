// CA-23 (spec 013), sin la pantalla de «Ingreso»: el servidor cerró la sesión de este celular y el
// mensaje que mandó llega hasta ella, lo descubra quien lo descubra (plan.md, «Contratos»). Aquí
// «Ingreso» es una pantalla vacía que anota el recado; lo que se lee en la de verdad lo prueba
// `cierre-pantallas.test.tsx`.
import { router } from 'expo-router';
import { act, fireEvent, renderRouter } from 'expo-router/testing-library';

import { cerrarApp } from '../productos/tests/catalogo';
import { botonDeHoja, casillaDeCantidad } from '../productos/tests/stock';
import { elegir, HOY, pulsar } from '../ventas/tests/pantallas';
import { irA, LECHE, TIENDA } from '../ventas/tests/ventas';
import {
  almacen,
  avanzar,
  type CualOperacion,
  demora,
  error,
  escribir,
  guardarSesion,
  llenarCambio,
  MENSAJE,
  OTRO_TOKEN,
  prepararCelular,
  sesionGuardada,
  TOKEN,
} from './tests/apoyo';
import { laNavegacion, losRecados, SOLO_DEL_SERVIDOR } from './tests/celulares';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('./tests/apoyo')>('./tests/apoyo').almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('./tests/apoyo')>('./tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
/** El recado de cada vez que se abrió «Ingreso»; `undefined`, el texto de siempre. */
let motivos: (string | undefined)[];

beforeEach(() => {
  jest.useFakeTimers();
  irA(HOY);
  servidor = prepararCelular();
  servidor.productos = TIENDA;
  motivos = [];
  losRecados().olvidarRecados();
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

function Ingreso() {
  motivos.push(losRecados().useRecado('cierre'));
  return null;
}

/** La app entera, con sesión, en esa ruta y con ese «Ingreso». */
async function abrirEn(ruta: string) {
  guardarSesion();
  demora.ms = 10;
  const app = await renderRouter(
    { appDir: './src/app', overrides: { ingreso: Ingreso } },
    { initialUrl: ruta },
  );
  irA(HOY);
  await avanzar(200);
  demora.ms = 0;
  await avanzar(800);
  return app;
}
const cerrada = error(401, 'sesion_cerrada', SOLO_DEL_SERVIDOR);

const QUIENES: [string, string, CualOperacion, () => Promise<unknown>][] = [
  ['la lista de productos', '/inicio', 'listar_productos', () => avanzar(31_000)],
  ['la de clientes', '/fiados', 'listar_clientes', () => avanzar(31_000)],
  [
    '«Cambiar mi PIN»',
    '/cambiar-pin',
    'cambiar_pin',
    async () => {
      await llenarCambio();
      await pulsar('Cambiar mi PIN');
    },
  ],
  [
    'guardar un producto',
    '/producto/nuevo',
    'guardar_producto_dueno',
    async () => {
      await escribir('Nombre', 'Galleta inventada');
      await escribir('Precio de venta', '1.50');
      await pulsar('Guardar producto');
    },
  ],
  [
    'anotar una llegada',
    `/llegada/${LECHE.id}`,
    'recibir_mercaderia_dueno',
    async () => {
      await fireEvent.changeText(await casillaDeCantidad(), '3');
      await fireEvent.press(await botonDeHoja());
    },
  ],
  [
    'corregir el stock',
    `/corregir/${LECHE.id}`,
    'corregir_stock',
    async () => {
      await fireEvent.changeText(await casillaDeCantidad(), '3');
      await elegir(/^Conté y no coincidía$/);
      await fireEvent.press(await botonDeHoja());
    },
  ],
];

describe('CA-23 · el mensaje del servidor llega a «Ingreso»', () => {
  it.each(QUIENES)('si lo descubre %s', async (_, ruta, operacion, provocar) => {
    const app = await abrirEn(ruta);
    servidor.responder(operacion, cerrada);
    await provocar();
    await avanzar(500);
    expect(app.getPathname()).toBe('/ingreso');
    expect(motivos[0]).toBe(SOLO_DEL_SERVIDOR);
    expect(almacen.has('sesion')).toBe(false);
  });

  it('si lo descubre el costo de un producto', async () => {
    servidor.responder('ver_producto_dueno', cerrada);
    const app = await abrirEn(`/producto/${LECHE.id}`);
    expect(app.getPathname()).toBe('/ingreso');
    expect(motivos[0]).toBe(SOLO_DEL_SERVIDOR);
  });

  it.each([
    MENSAJE.otroCelular,
    MENSAJE.cerradoPorElDueno,
    MENSAJE.sesionCerrada,
  ])('letra por letra: «%s»', async (mensaje) => {
    await abrirEn('/inicio');
    servidor.cerrarEste(mensaje);
    await avanzar(31_000);
    expect(motivos[0]).toBe(mensaje);
  });
});

describe('plan.md, «Contratos» · `navegacion.ts`', () => {
  it('`irPorCierre` va a «Ingreso» y deja el mensaje: `irSinVuelta` no lo borra', async () => {
    const app = await abrirEn('/inicio');
    await act(() => laNavegacion().irPorCierre(router, SOLO_DEL_SERVIDOR));
    await avanzar(300);
    expect(app.getPathname()).toBe('/ingreso');
    expect(motivos[0]).toBe(SOLO_DEL_SERVIDOR);
  });

  it('el mensaje no viaja en la dirección', async () => {
    const app = await abrirEn('/inicio');
    await act(() => laNavegacion().irPorCierre(router, SOLO_DEL_SERVIDOR));
    await avanzar(300);
    expect(motivos[0]).toBe(SOLO_DEL_SERVIDOR);
    expect(decodeURIComponent(app.getPathnameWithParams())).not.toMatch(/Motivo|7043/);
  });

  it('se lee una sola vez', async () => {
    await abrirEn('/inicio');
    await act(() => laNavegacion().irPorCierre(router, SOLO_DEL_SERVIDOR));
    await avanzar(300);
    expect(motivos[0]).toBe(SOLO_DEL_SERVIDOR);
    const antes = motivos.length;
    await act(() => router.replace('/registro'));
    await avanzar(300);
    await act(() => router.replace('/ingreso'));
    await avanzar(300);
    expect(motivos.length).toBeGreaterThan(antes);
    expect(motivos.at(-1)).toBeUndefined();
  });

  it('un cierre de una sesión que ya no es la guardada no lleva a nadie ni deja recado', async () => {
    const app = await abrirEn('/inicio');
    const NUEVA = { token: OTRO_TOKEN, bodega: { id: 'inventada', nombre: 'Bodega inventada' } };
    almacen.set('sesion', JSON.stringify(NUEVA));
    let quedo: unknown;
    await act(async () => {
      quedo = await laNavegacion().cerradaPorElServidor(router, TOKEN, SOLO_DEL_SERVIDOR);
    });
    await avanzar(300);
    expect(quedo).toBe('otra');
    expect(sesionGuardada()).toEqual(NUEVA);
    expect(app.getPathname()).toBe('/inicio');
    await act(() => router.replace('/ingreso'));
    await avanzar(300);
    expect(motivos.length).toBeGreaterThan(0);
    expect(motivos.filter((motivo) => motivo !== undefined)).toEqual([]);
  });
});
