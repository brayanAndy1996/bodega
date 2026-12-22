// «Salir» y `sesion_cerrada` desde las pantallas borran el catálogo (spec 004, CA-14).
import { screen } from 'expo-router/testing-library';

import {
  abrirApp,
  almacen,
  avanzar,
  error,
  guardarSesion,
  irAAjustes,
  irACambiarPin,
  llenarCambio,
  MENSAJE,
  prepararCelular,
  tocable,
  tocar,
} from '../acceso/tests/apoyo';
import { falla } from '../tests/expo-sqlite';
import { abrirCatalogo, verCatalogo } from './catalogo';
import { abrirComo, AJENA, cerrarApp, correr, restosDe, SESION } from './tests/catalogo';
import { productos, unProducto } from './tests/datos';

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
  servidor = prepararCelular();
});
afterEach(() => {
  expect(servidor.violaciones).toEqual([]);
  jest.restoreAllMocks();
});

const cerrada = error(401, 'sesion_cerrada', MENSAJE.sesionCerrada);
const LISTA = productos(3);

/** El celular ya bajó los productos y se volvió a abrir la app. */
async function conCatalogoGuardado() {
  servidor.productos = LISTA;
  await abrirComo();
  expect(restosDe(LISTA)).toHaveLength(6);
  await cerrarApp();
}

const vias: [string, () => Promise<void>][] = [
  [
    '«Salir»',
    async () => {
      await irAAjustes();
      await tocar('Salir');
      await tocable('Empezar');
    },
  ],
  [
    '«Salir» con la sesión ya cerrada',
    async () => {
      servidor.responder('salir', cerrada);
      await irAAjustes();
      await tocar('Salir');
      await screen.findByText(MENSAJE.sesionCerrada);
    },
  ],
  [
    '«sesion_cerrada» al cambiar el PIN',
    async () => {
      servidor.responder('cambiar_pin', cerrada);
      await irACambiarPin();
      await llenarCambio();
      await tocar('Cambiar mi PIN');
      await screen.findByText(MENSAJE.sesionCerrada);
    },
  ],
  [
    '«sesion_cerrada» al bajar la lista',
    async () => {
      servidor.responder('listar_productos', cerrada);
      await abrirApp();
      await screen.findByText(MENSAJE.sesionCerrada);
    },
  ],
];

it.each(vias)('CA-14 · tras %s, `catalogo.db` no tiene productos', async (_, via) => {
  await conCatalogoGuardado();
  await via();
  await avanzar(1000);
  expect(almacen.has('sesion')).toBe(false);
  expect(restosDe(LISTA)).toEqual([]);
  expect(verCatalogo().productos).toEqual([]);
});

it('CA-14 · con el catálogo abierto, «Salir» lo borra y ya no pide más', async () => {
  servidor.productos = LISTA;
  guardarSesion();
  await irAAjustes();
  void abrirCatalogo(SESION);
  await correr();
  expect(restosDe(LISTA)).toHaveLength(6);
  await tocar('Salir');
  await tocable('Empezar');
  await avanzar(1000);
  const pedidos = servidor.pedidos.length;
  await avanzar(65_000);
  expect(servidor.pedidos).toHaveLength(pedidos);
  expect(restosDe(LISTA)).toEqual([]);
});

it('CA-14 · si no se pudo borrar, se sale igual y otra cuenta no ve ninguno', async () => {
  await conCatalogoGuardado();
  await irAAjustes();
  falla.error = new Error('disk I/O error');
  await tocar('Salir');
  await tocable('Empezar');
  expect(almacen.has('sesion')).toBe(false);

  falla.error = null;
  await cerrarApp();
  servidor.productos = [unProducto(201, { nombre: 'Producto de la otra bodega' })];
  await abrirComo(AJENA);
  expect(verCatalogo().productos).toStrictEqual(servidor.productos);
  expect(restosDe(LISTA)).toEqual([]);
});
