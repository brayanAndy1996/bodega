// Entrar, los enlaces y la barra (spec 006, CA-29 y CA-30).
import { router } from 'expo-router';
import { act, screen } from 'expo-router/testing-library';

import {
  almacen,
  avanzar,
  expuestoEnAlgunLado,
  guardarSesion,
  llenarIngreso,
  llenarRegistro,
  prepararCelular,
  tocable,
  tocar,
  abrirApp,
} from '../acceso/tests/apoyo';
import {
  abrirInicio,
  arrancar,
  BARRA,
  botones,
  cerrar,
  cobrando,
  confirmar,
  HOY,
  pulsar,
  seLee,
  vender,
} from './tests/pantallas';
import { CO_01, LECHE, TIENDA } from './tests/ventas';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  servidor = prepararCelular();
});
afterEach(() => {
  expect(servidor.violaciones).toEqual([]);
  jest.restoreAllMocks();
});

const sinVenta = async (ruta: string) => {
  guardarSesion();
  servidor.productos = TIENDA;
  const app = await arrancar(HOY, ruta);
  await avanzar(1000);
  return app;
};

describe('CA-29 · al entrar se llega a Inicio', () => {
  it('con la sesión guardada', async () => {
    guardarSesion();
    const app = await abrirApp();
    await tocable('Ajustes');
    expect(app.getPathname()).toBe('/inicio');
  });

  it('tras ingresar', async () => {
    const app = await abrirApp();
    await pulsar('Ya tengo cuenta');
    await llenarIngreso();
    await tocar('Ingresar');
    await tocable('Ajustes');
    expect(app.getPathname()).toBe('/inicio');
  });

  it('tras crear la bodega', async () => {
    const app = await abrirApp();
    await pulsar('Empezar');
    await llenarRegistro();
    await tocar('Crear mi bodega');
    await tocable('Ajustes');
    expect(app.getPathname()).toBe('/inicio');
  });
});

describe('CA-30 · un enlace sin venta lleva a Inicio', () => {
  it.each(['/cobrar', '/venta-lista', '/cobrar?total=64646', '/venta-lista?vuelto=64646'])(
    '%s',
    async (ruta) => {
      const app = await sinVenta(ruta);
      expect(app.getPathname()).toBe('/inicio');
      await tocable('Ajustes');
      expect(expuestoEnAlgunLado('646.46')).toEqual([]);
      expect(expuestoEnAlgunLado('64646')).toEqual([]);
      expect(screen.queryByText('Venta registrada')).toBeNull();
      expect(servidor.de('vender')).toEqual([]);
    },
  );

  it('/venta sin venta dice que está vacía', async () => {
    const app = await sinVenta('/venta');
    await seLee('Tu venta está vacía.');
    expect(app.getPathname()).toBe('/venta');
    await pulsar('Volver');
    expect(app.getPathname()).toBe('/inicio');
  });

  it('con la app abierta y después de cobrar, «/cobrar» también lleva a Inicio', async () => {
    const app = await abrirInicio(servidor);
    await cobrando(...CO_01);
    await confirmar();
    await pulsar('Volver al inicio');
    await act(() => router.push('/cobrar'));
    await avanzar(1000);
    expect(app.getPathname()).toBe('/inicio');
    expect(servidor.de('vender')).toHaveLength(1);
  });

  it('tras cerrar la app, «/venta-lista» con una venta a medias lleva a Inicio', async () => {
    await abrirInicio(servidor);
    await vender([LECHE, 1]);
    await cerrar();
    const app = await arrancar(HOY, '/venta-lista');
    await avanzar(1000);
    expect(app.getPathname()).toBe('/inicio');
  });

  it.each(['/inicio', '/venta', '/cobrar', '/venta-lista'])(
    'sin sesión, %s va a la bienvenida',
    async (ruta) => {
      const app = await arrancar(HOY, ruta);
      await avanzar(1000);
      await tocable('Empezar');
      expect(app.getPathname()).toBe('/');
      expect(almacen.has('sesion')).toBe(false);
      expect(servidor.pedidos).toEqual([]);
    },
  );
});

describe('CA-29 · la barra', () => {
  it('va en Inicio, Productos y Detalle, y en ninguna de las de vender', async () => {
    const app = await abrirInicio(servidor);
    const barra = () => BARRA.map((n) => botones(n).length);
    expect(barra()).toEqual([1, 1, 1, 1, 1]);
    await pulsar('Productos');
    expect(barra()).toEqual([1, 1, 1, 1, 1]);
    await pulsar(/Leche Gloria/);
    await tocable('Editar producto');
    expect(barra()).toEqual([1, 1, 1, 1, 1]);
    await pulsar('Inicio');
    expect(app.getPathname()).toBe('/inicio');
    await cobrando([LECHE, 1]);
    expect(barra()).toEqual([0, 0, 0, 0, 0]);
    await pulsar('Volver');
    expect(app.getPathname()).toBe('/venta');
    expect(botones('Productos')).toEqual([]);
    await pulsar('Cobrar');
    await confirmar();
    expect(barra()).toEqual([0, 0, 0, 0, 0]);
  });
});
