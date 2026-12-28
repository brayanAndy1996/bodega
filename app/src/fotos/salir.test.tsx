// CA-21 desde las pantallas (spec 019): «Salir», la sesión cerrada y otra bodega no dejan ninguna foto
// en el celular, y la que llega tarde no se escribe.
import { screen } from 'expo-router/testing-library';

import {
  almacen,
  avanzar,
  fallas,
  llenarIngreso,
  MENSAJE,
  OTRO_TOKEN,
  prepararCelular,
  tocable,
  tocar,
} from '../acceso/tests/apoyo';
import { AJENA, cerrarApp } from '../productos/tests/catalogo';
import { GLORIA, PINA } from '../productos/tests/datos';
import { abrirLista, tarjeta } from '../productos/tests/pantallas';
import { asentar, conFoto, delServidor, fotosALaVista, rutaDeFoto } from './tests/apoyo';
import { enDisco, prepararModulos } from './tests/modulos';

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
jest.mock('expo-image-picker', () =>
  jest.requireActual<typeof import('./tests/modulos')>('./tests/modulos').selector,
);
jest.mock('expo-image-manipulator', () =>
  jest.requireActual<typeof import('./tests/modulos')>('./tests/modulos').achicador,
);

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  servidor = prepararCelular();
  prepararModulos();
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.restoreAllMocks();
});

async function conDosFotos() {
  const app = await abrirLista(servidor, [conFoto(servidor, GLORIA, 1), conFoto(servidor, PINA, 2)]);
  await asentar();
  expect(enDisco()).toEqual([rutaDeFoto(1), rutaDeFoto(2)]);
  return app;
}
async function salir() {
  await tocar('Inicio');
  await tocar('Ajustes');
  await tocar('Salir');
  await avanzar(1000);
}

it('CA-21 · tras «Salir» no queda ninguna', async () => {
  await conDosFotos();
  await salir();
  await tocable('Empezar');
  expect(almacen.has('sesion')).toBe(false);
  expect(enDisco()).toEqual([]);
});

it('CA-21 · ni con la sesión cerrada desde otro celular', async () => {
  await conDosFotos();
  servidor.cerrarEste(MENSAJE.sesionCerrada);
  await avanzar(31_000);
  expect(await screen.findByText(MENSAJE.sesionCerrada)).toBeOnTheScreen();
  expect(enDisco()).toEqual([]);
});

it('CA-21 · al entrar otra bodega solo están las suyas', async () => {
  await conDosFotos();
  await salir();
  servidor.productos = [conFoto(servidor, PINA, 3)];
  servidor.responder('ingresar', {
    status: 201,
    cuerpo: { token: OTRO_TOKEN, bodega: AJENA.bodega },
  });
  await tocar('Ya tengo cuenta');
  await llenarIngreso();
  await tocar('Ingresar');
  await tocar('Productos');
  await asentar();
  expect(fotosALaVista(await tarjeta(PINA.nombre))).toEqual([delServidor(3)]);
  expect(enDisco()).toEqual([rutaDeFoto(3, AJENA.bodega.id)]);
});

it('CA-21 · la que llega después de «Salir» no se escribe', async () => {
  const soltar = servidor.retener('ver_foto');
  await abrirLista(servidor, [conFoto(servidor, GLORIA, 1)]);
  await asentar();
  expect(servidor.fotosPedidas()).toHaveLength(1);
  await salir();
  await tocable('Empezar');
  soltar('normal');
  await asentar();
  expect(enDisco()).toEqual([]);
});

it('CA-21 · si el celular no pudo cerrar la sesión, siguen con ella', async () => {
  await conDosFotos();
  fallas.borrar.add('sesion');
  await salir();
  expect(almacen.has('sesion')).toBe(true);
  expect(enDisco()).toHaveLength(2);
});
