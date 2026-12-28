// CA-23 (spec 019): una app instalada antes de la 019 no trae `expo-image-picker` ni
// `expo-image-manipulator`, que aquí lanzan al cargarse. «Foto» pide instalarla otra vez y lo demás
// funciona. Y con un servidor anterior, el producto se guarda sin foto.
import { screen } from 'expo-router/testing-library';

import {
  avanzar,
  avisos,
  escribir,
  escrito,
  prepararCelular,
  tocable,
  tocar,
} from '../acceso/tests/apoyo';
import { cerrarApp } from '../productos/tests/catalogo';
import { GLORIA } from '../productos/tests/datos';
import { abrirNuevo, tarjeta, TEXTO } from '../productos/tests/pantallas';
import {
  conFoto,
  delServidor,
  enLaCaja,
  fotosALaVista,
  guardar,
  irAFoto,
  loDeReducir,
  T,
  volver,
} from './tests/apoyo';
import { copiaDelSelector, enDisco, prepararModulos } from './tests/modulos';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);
jest.mock('expo-file-system', () =>
  jest.requireActual<typeof import('./tests/modulos')>('./tests/modulos').archivos,
);
const cargas: string[] = [];
const mockCargar = (cual: string) => cargas.push(cual);
jest.mock('expo-image-picker', () => {
  mockCargar('selector');
  throw new Error("Cannot find native module 'ExponentImagePicker'");
});
jest.mock('expo-image-manipulator', () => {
  mockCargar('achicador');
  throw new Error("Cannot find native module 'ExpoImageManipulator'");
});

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  jest.useFakeTimers();
  servidor = prepararCelular();
  prepararModulos();
  cargas.length = 0;
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.restoreAllMocks();
});

it('CA-23 · `reducir` lo dice sin lanzar, y no deja nada', async () => {
  await expect(loDeReducir().reducir(copiaDelSelector(1, 4000, 3000))).resolves.toEqual({
    estado: 'sin_modulo',
  });
  expect(enDisco()).toEqual([]);
});

it.each([T.tomar, T.galeria])(
  'CA-23 · «%s» pide instalarla otra vez, y el producto se guarda sin foto',
  async (boton) => {
    const app = await abrirNuevo(servidor, [GLORIA]);
    await escribir('Nombre', 'Huevo suelto');
    await escribir('Precio de venta', '0.70');
    await irAFoto();
    // Abrir la pantalla no carga nada: la cámara de siempre se ve igual.
    expect(cargas).toEqual([]);
    expect(screen.queryByText(T.sinModulo)).toBeNull();
    await tocar(boton);
    await avanzar(500);
    expect(cargas.length).toBeGreaterThan(0);
    expect(app.getPathname()).toBe('/foto');
    expect(screen.getByText(T.sinModulo)).toBeOnTheScreen();
    expect(enDisco()).toEqual([]);

    await volver();
    expect(await escrito('Nombre')).toBe('Huevo suelto');
    expect(enLaCaja()).toBeNull();
    await guardar();
    expect(await screen.findByText(TEXTO.guardado)).toBeOnTheScreen();
    expect(servidor.de('poner_foto')).toEqual([]);
  },
);

it('CA-23 · las fotos que puso otro celular se ven, y se vende igual', async () => {
  const app = await abrirNuevo(servidor, [conFoto(servidor, GLORIA, 1)]);
  await volver();
  expect(fotosALaVista(await tarjeta(GLORIA.nombre))).toEqual([delServidor(1)]);
  await tocar('Escanear');
  await tocable('Escribir el número');
  expect(app.getPathname()).toBe('/escanear');
  expect(cargas).toEqual([]);
});

it('CA-23 · con un servidor anterior, que no manda `foto`, no se pide ninguna', async () => {
  await abrirNuevo(servidor, [GLORIA]);
  await tocable(T.tomarOpcional);
  await escribir('Nombre', 'Huevo suelto');
  await escribir('Precio de venta', '0.70');
  await guardar();
  expect(await screen.findByText(TEXTO.guardado)).toBeOnTheScreen();
  expect(avisos()).toEqual([TEXTO.guardado]);
  const deFotos = servidor.pedidos.filter((p) => p.ruta.includes('foto'));
  expect(deFotos).toEqual([]);
});
