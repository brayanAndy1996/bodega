// Ajustes (003, CA-17; plan.md, «Pantallas», 18). «Salir» se prueba en sesion.test.tsx.
import { screen } from 'expo-router/testing-library';

import {
  abrirApp,
  almacen,
  avisos,
  DISPOSITIVO,
  expuestoEnAlgunLado,
  irAAjustes,
  MENSAJE,
  nombresTocables,
  prepararCelular,
  TOKEN,
  tocable,
  tocar,
  uuid,
  irALaLista,
} from './tests/apoyo';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('./tests/apoyo')>('./tests/apoyo').almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('./tests/apoyo')>('./tests/apoyo').cripto,
);

const NOMBRE = 'Bodega La Esquina inventada';
const TEXTOS = [
  'Ajustes',
  'Tus datos están guardados en internet',
  'Si pierdes o cambias tu celular, entra con tu número y tu PIN.',
  NOMBRE,
  'Nombre de tu bodega',
  // 028, CA-9: la fila de la tiquetera.
  'Tiquetera',
  'Conecta una para imprimir tus ventas',
  'Cambiar mi PIN',
  'Te pedirá el PIN de ahora',
  // 013, CA-18: la fila de los celulares.
  'Celulares con tu cuenta',
  'Mira cuáles están abiertos',
  'Salir',
  'Para volver necesitas tu celular y tu PIN',
  'La app se abre sin pedir tu PIN. Ponle clave a la pantalla de tu celular.',
];

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  servidor = prepararCelular();
  almacen.set('dispositivo', DISPOSITIVO);
  almacen.set('sesion', JSON.stringify({ token: TOKEN, bodega: { id: uuid(1), nombre: NOMBRE } }));
});
afterEach(() => {
  expect(servidor.violaciones).toEqual([]);
  jest.restoreAllMocks();
});

const verTextos = () => {
  for (const texto of TEXTOS) {
    expect(screen.queryAllByText(texto).length ? texto : `falta: ${texto}`).toBe(texto);
  }
};

describe('CA-17 · Ajustes', () => {
  it('tiene los textos del diseño, con el nombre de la bodega, sin el token', async () => {
    await irAAjustes();
    verTextos();
    expect(avisos()).toEqual([]);
    expect(screen.queryByText(MENSAJE.pinCambiado)).toBeNull();
    expect(expuestoEnAlgunLado(TOKEN)).toEqual([]);
  });

  it('solo se tocan «Volver», «Tiquetera», «Cambiar mi PIN», «Celulares con tu cuenta» y «Salir»: ni la bodega ni una barra inferior', async () => {
    await irAAjustes();
    expect(nombresTocables().sort()).toEqual([
      'Cambiar mi PIN', 'Celulares con tu cuenta', 'Salir', 'Tiquetera', 'Volver',
    ]);
  });

  it('sin conexión abre igual y muestra el nombre guardado', async () => {
    servidor.responder('listar_productos', 'sin_conexion');
    await abrirApp();
    await screen.findByText(MENSAJE.sinConexion);
    await tocar('Ajustes');
    await tocable('Cambiar mi PIN');
    verTextos();
    expect(screen.queryByText(MENSAJE.sinConexion)).toBeNull();
  });

  it('también abre mientras la lista todavía está cargando', async () => {
    servidor.responder('listar_productos', 'colgado');
    await abrirApp();
    await tocar('Ajustes');
    await tocable('Cambiar mi PIN');
    verTextos();
  });

  it('«Volver» regresa a la lista', async () => {
    await irAAjustes();
    await tocar('Volver');
    await irALaLista();
    expect(await screen.findByText('Leche inventada')).toBeOnTheScreen();
    expect(screen.getByRole('header', { name: 'Productos' })).toBeOnTheScreen();
    await tocar('Inicio');
    expect(await tocable('Ajustes')).toBeOnTheScreen();
  });
});
