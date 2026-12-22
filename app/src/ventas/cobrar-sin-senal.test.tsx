// 06b Cobrar con el disco lleno (spec 007, CA-20) y 08c Venta lista (CA-8 y CA-9).
import { screen } from 'expo-router/testing-library';

import { avanzar, prepararCelular } from '../acceso/tests/apoyo';
import { falla } from '../tests/expo-sqlite';
import { filasDeCola } from './tests/archivos';
import {
  agregar,
  confirmar,
  irACobrar,
  leido,
  lineas,
  pulsar,
  seLee,
  venta,
  vender,
} from './tests/pantallas';
import { A_LAS_48, conSenal, DOS_DIAS, sinSenal, TEXTO_007 as T } from './tests/sin-senal';
import { LECHE, PAN } from './tests/ventas';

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
  falla.sinEspacio = false;
  expect(servidor.violaciones).toEqual([]);
  jest.restoreAllMocks();
});

const HOY = Date.parse('2026-12-22T15:42:00Z');

describe('CA-20 · con el celular lleno', () => {
  async function cobrandoConDiscoLleno() {
    await conSenal(servidor, HOY);
    await vender([LECHE, 1], [PAN, 5]);
    await irACobrar();
    falla.sinEspacio = true;
  }

  it('el primer intento pide tocar otra vez; el segundo dice qué hacer', async () => {
    await cobrandoConDiscoLleno();
    await pulsar('Confirmar venta');
    await seLee(T.noPudoGuardar);
    expect(leido()).not.toContain('Quizá está lleno');
    await pulsar('Confirmar venta');
    await seLee(T.noPuede);
    expect(leido()).not.toContain(T.noPudoGuardar);
    expect(lineas()).toHaveLength(2);
    await pulsar('Confirmar venta');
    await seLee(T.noPuede);
    expect(screen.queryByText('Venta registrada')).toBeNull();
    expect(servidor.ventas()).toEqual([]);
  });

  it('con espacio otra vez, confirmar guarda una sola', async () => {
    await cobrandoConDiscoLleno();
    await pulsar('Confirmar venta');
    await pulsar('Confirmar venta');
    await seLee(T.noPuede);
    falla.sinEspacio = false;
    await confirmar();
    await avanzar(31_000);
    expect(servidor.ventas()).toHaveLength(1);
    expect(filasDeCola()).toEqual([]);
    expect(venta().porEnviar).toEqual([]);
  });

  it('la cuenta empieza de nuevo tras una que sí se guardó', async () => {
    await cobrandoConDiscoLleno();
    await pulsar('Confirmar venta');
    falla.sinEspacio = false;
    await confirmar();
    await pulsar('Volver al inicio');
    await pulsar(agregar('Huevo'));
    await irACobrar();
    falla.sinEspacio = true;
    await pulsar('Confirmar venta');
    await seLee(T.noPudoGuardar);
    expect(leido()).not.toContain('Quizá está lleno');
  });
});

describe('CA-8 · «Venta lista» dice cuándo se envían', () => {
  async function venderSinSenal(ahora: number) {
    await sinSenal(servidor, ahora);
    await vender([LECHE, 1]);
    await irACobrar();
    await confirmar();
  }

  it('con la app abierta', async () => {
    await venderSinSenal(HOY);
    await seLee(T.guardada);
    expect(leido()).not.toContain('Tienes hasta');
  });

  it('desde las 48 horas, hasta cuándo hay para conectarse, en lugar de lo otro', async () => {
    await venderSinSenal(DOS_DIAS);
    await seLee('Guardada en tu celular. Tienes hasta mañana, 4:15 p. m., para conectarte.');
    expect(leido()).not.toContain('Se enviará sola');
  });

  it('a las 47:59 todavía lo de siempre', async () => {
    await venderSinSenal(A_LAS_48 - 60_000);
    await seLee(T.guardada);
  });

  it('cuando ya se envió no dice nada', async () => {
    await conSenal(servidor, HOY);
    await vender([LECHE, 1]);
    await irACobrar();
    await confirmar();
    await avanzar(5000);
    expect(leido()).not.toMatch(/Guardada en tu celular|app esté abierta/);
  });
});
