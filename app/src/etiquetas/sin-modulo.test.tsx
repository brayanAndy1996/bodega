// CA-22 (spec 018): una app instalada antes de la 018 no trae `expo-sharing`, que aquí lanza al
// cargarse. «Etiquetas» pide instalarla otra vez y lo demás funciona.
import { screen } from 'expo-router/testing-library';

import { avanzar, avisos, prepararCelular, tocable, tocar } from '../acceso/tests/apoyo';
import { abrirEtiquetas, crear, PAN, poner, T } from './tests/apoyo';
import { disco, prepararModulos } from './tests/modulos';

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
let cargas = 0;
const mockCargar = () => (cargas += 1);
jest.mock('expo-sharing', () => {
  mockCargar();
  throw new Error("Cannot find native module 'ExpoSharing'");
});

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  servidor = prepararCelular();
  prepararModulos();
});
afterEach(() => {
  expect(servidor.violaciones).toEqual([]);
  jest.restoreAllMocks();
});

it('CA-22 · abre, no carga el módulo hasta tocar «Crear», y lo demás funciona', async () => {
  const app = await abrirEtiquetas(servidor);
  await poner(PAN, '2');
  expect(cargas).toBe(0);
  await crear('Crear 2 etiquetas');
  expect(cargas).toBeGreaterThan(0);
  expect(avisos()).toEqual([T.sinModulo]);
  expect(disco.archivos.size).toBe(0);
  await tocar('Volver');
  await avanzar(300);
  expect(app.getPathname()).toBe('/productos');
  await tocar('Producto nuevo');
  await avanzar(300);
  expect(screen.getByText('Producto nuevo')).toBeOnTheScreen();
  await tocar('Volver');
  await avanzar(300);
  await tocar('Inicio');
  await tocar('Ajustes');
  expect(await tocable('Tamaño de etiquetas')).toBeOnTheScreen();
});
