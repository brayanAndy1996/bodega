// 03d Escanear un producto recién creado en otro celular (spec 007, CA-25): si la bajada tarda,
// entra solo al aparecer, mientras la persona no haya hecho otra cosa.
import { avanzar, prepararCelular, tocable } from '../acceso/tests/apoyo';
import { unProducto } from '../productos/tests/datos';
import {
  abrirInicio,
  boton,
  escanear,
  irAEscanear,
  lineas,
  pulsar,
  seLee,
  tarjetaVerde,
  vender,
  vibraciones,
} from './tests/pantallas';
import { confirmada, GASEOSA, laVenta, LECHE, YAPE } from './tests/ventas';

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

const NUEVO = unProducto(70, { nombre: 'Galleta recién creada', precio: 120, version: 200 });

async function escaner() {
  await abrirInicio(servidor);
  await irAEscanear();
}

/** Otro celular lo crea, se escanea y la bajada tarda 5 segundos; devuelve cómo soltarla. */
async function escanearSinQueHayaBajado(operacion: 'listar_productos' | 'vender') {
  servidor.otroCelular(NUEVO);
  const soltar = servidor.retener(operacion);
  await escanear(NUEVO);
  return async () => {
    await avanzar(4700);
    soltar('normal');
    await avanzar(1000);
  };
}

describe('CA-25 · entra al aparecer', () => {
  it('sin tocar nada más: a la venta, con su vibración y su tarjeta', async () => {
    const vibro = vibraciones();
    await escaner();
    vibro();
    const llega = await escanearSinQueHayaBajado('listar_productos');
    await avanzar(3000);
    await seLee('No está entre los productos guardados');
    await llega();
    expect(lineas()).toEqual([[NUEVO.nombre, 1]]);
    await boton(tarjetaVerde(NUEVO.nombre));
    await seLee('Van 1');
    expect(vibro().at(-1)).toBe('entró');
    await avanzar(31_000);
    expect(lineas()).toEqual([[NUEVO.nombre, 1]]);
  });

  it('también cuando lo que se demora son las ventas por enviar', async () => {
    await abrirInicio(servidor);
    servidor.cortado = true;
    await vender([GASEOSA, 1]);
    await confirmada(laVenta(), YAPE);
    servidor.cortado = false;
    await irAEscanear();
    const llega = await escanearSinQueHayaBajado('vender');
    await llega();
    expect(lineas()).toEqual([[NUEVO.nombre, 1]]);
    await boton(tarjetaVerde(NUEVO.nombre));
  });

  it('si ya escaneó otro, no entra solo', async () => {
    await escaner();
    const llega = await escanearSinQueHayaBajado('listar_productos');
    await escanear(LECHE);
    await llega();
    expect(lineas()).toEqual([[LECHE.nombre, 1]]);
    await boton(tarjetaVerde(LECHE.nombre));
  });

  it('si tocó «Escribir el número», tampoco', async () => {
    await escaner();
    const llega = await escanearSinQueHayaBajado('listar_productos');
    await avanzar(3000);
    await pulsar('Escribir el número');
    await llega();
    expect(lineas()).toEqual([]);
  });

  it('si tocó «Crear producto», tampoco', async () => {
    await escaner();
    await escanear(NUEVO);
    await pulsar('Crear producto');
    servidor.otroCelular(NUEVO);
    await avanzar(31_000);
    expect(lineas()).toEqual([]);
    await pulsar('Volver');
    await avanzar(1000);
    expect(lineas()).toEqual([]);
  });

  it('si salió de la pantalla, tampoco, ni al volver a ella', async () => {
    await escaner();
    const llega = await escanearSinQueHayaBajado('listar_productos');
    await pulsar('Volver');
    await llega();
    expect(lineas()).toEqual([]);
    await irAEscanear();
    await tocable('Escribir el número');
    await avanzar(1000);
    expect(lineas()).toEqual([]);
  });
});
