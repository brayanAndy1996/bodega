// Muchas ventas por enviar (spec 007, CA-19 y CA-24; ADR 0006): al volver la señal, y al salir y
// volver a entrar. Con los mismos módulos que la app y una pantalla cualquiera de productos a la
// vista. Morir en medio, en `cortes.test.ts`.
import type { Producto } from '@mi-bodega/cliente';
import { screen } from 'expo-router/testing-library';

import { avanzar, OTRO_TOKEN, prepararCelular } from '../acceso/tests/apoyo';
import { actualizarCatalogo, borrarCatalogo, verCatalogo } from '../productos/catalogo';
import {
  cerrarApp,
  correr,
  escribirCatalogoAnterior,
  SESION,
} from '../productos/tests/catalogo';
import { unProducto } from '../productos/tests/datos';
import { abrirPantalla, seVe, stocksPintados, stocksVistos } from './tests/app';
import { colaDe, escribirVentasDeLa006 } from './tests/archivos';
import {
  confirmada,
  GASEOSA as DE_LA_TIENDA,
  irA,
  laVenta,
  LECHE,
  llenar,
  PAN,
  terminar,
  YAPE,
} from './tests/ventas';
import { enviarConPlazo } from './useVentas';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

/** A S/ 3.00. Hay 600: vendidas 500, quedan 100. */
const GASEOSA: Producto = { ...DE_LA_TIENDA, stock: 600 };
const LISTA = [LECHE, GASEOSA, PAN];
const DE_NUEVO = { ...SESION, token: OTRO_TOKEN };

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  jest.useFakeTimers();
  irA(Date.parse('2026-12-22T15:42:00Z'));
  servidor = prepararCelular();
  servidor.productos = LISTA;
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const pendientes = () => laVenta().verVentas().porEnviar.map((v) => v.id);
const guardadas = () => servidor.ventas().map((v) => v.id);

/** Deja correr hasta que no falte ninguna; la red simulada contesta al instante. */
async function hastaVaciar() {
  for (let i = 0; i < 100 && pendientes().length > 0; i += 1) await correr();
  expect(pendientes()).toEqual([]);
  await correr();
}

async function vender1(producto: Producto) {
  await llenar(laVenta(), [producto, 1]);
  return confirmada(laVenta(), YAPE);
}

describe('CA-19 · al volver la señal', () => {
  /** El celular ya tenía la lista y esas ventas de 1 gaseosa. */
  function conCola(cuantas: number) {
    const cola = colaDe(cuantas, GASEOSA);
    escribirCatalogoAnterior(LISTA);
    escribirVentasDeLa006({ cola });
    return cola.map((v) => v.id);
  }

  it('500: una por pedido, 501 pedidos en total, y el stock que se ve no salta', async () => {
    const ids = conCola(500);
    await abrirPantalla();
    await hastaVaciar();
    expect(servidor.enviadas()).toEqual(ids);
    expect(servidor.de('listar_productos')).toHaveLength(1);
    // 010: aparte, los clientes, que bajan después de los productos.
    expect(servidor.pedidos.filter((p) => p.operacion !== 'listar_clientes')).toHaveLength(501);
    expect(guardadas()).toEqual(ids);
    expect(servidor.ventas().reduce((suma, v) => suma + v.total, 0)).toBe(150_000);
    expect(servidor.producto(GASEOSA.id).stock).toBe(100);
    expect(stocksVistos(GASEOSA)).toEqual([100]);
    expect(stocksPintados(GASEOSA)).toEqual([100]);
  });

  it('mientras tanto se vende igual, y la venta nueva entra al final', async () => {
    const ids = conCola(20);
    servidor.responder('vender', ...Array<'normal'>(7).fill('normal'));
    const soltar = servidor.retener('vender');
    await abrirPantalla();
    expect(guardadas()).toEqual(ids.slice(0, 7));
    expect(seVe(GASEOSA)?.stock).toBe(580);

    const nuevas = [await vender1(GASEOSA), await vender1(LECHE)];
    expect(pendientes()).toEqual([...ids.slice(7), ...nuevas]);
    expect(seVe(GASEOSA)?.stock).toBe(579);
    soltar('normal');
    await hastaVaciar();
    expect(servidor.enviadas()).toEqual([...ids, ...nuevas]);
    expect(guardadas()).toEqual([...ids, ...nuevas]);
    expect(stocksVistos(GASEOSA)).toEqual([580, 579]);
    expect(stocksVistos(LECHE)).toEqual([24, 23]);
  });

  it('«Salir» no espera más de 3 segundos a que se envíen', async () => {
    const ids = conCola(5);
    servidor.retener('vender');
    await abrirPantalla();
    let termino = false;
    void enviarConPlazo().then(() => (termino = true));
    await avanzar(2_900);
    expect(termino).toBe(false);
    await avanzar(100);
    expect(termino).toBe(true);
    expect(pendientes()).toEqual(ids);
  });
});

describe('CA-24 · salir con ventas por enviar y volver a entrar', () => {
  /** Lo que hace «Salir»: se van la sesión, la lista y la venta a medias; la cola queda. */
  async function salir() {
    await terminar(borrarCatalogo());
    await terminar(laVenta().olvidarVentaActual());
    laVenta().cerrarVentas();
    await correr();
    await screen.unmount();
    await cerrarApp();
    servidor.pedidos.length = 0;
  }

  it('con 500, los productos salen con la primera bajada y se vende enseguida', async () => {
    escribirVentasDeLa006({ cola: colaDe(500, GASEOSA) });
    const soltar = servidor.retener('vender');
    await abrirPantalla(DE_NUEVO);
    // Todavía no contestaron ninguna.
    expect(guardadas()).toEqual([]);
    expect(pendientes()).toHaveLength(500);
    expect(verCatalogo()).toMatchObject({ completo: true, fallo: null });
    expect(verCatalogo().productos).toHaveLength(3);
    expect(seVe(LECHE)).toEqual(LECHE);

    const nueva = await vender1(LECHE);
    expect(pendientes()).toHaveLength(501);
    expect(pendientes().at(-1)).toBe(nueva);
    // Que lleguen todas ya lo prueba CA-19: aquí se corta para no enviarlas otra vez.
    soltar('sin_conexion');
    await correr();
    expect(pendientes()).toHaveLength(501);
  });

  it('salen todas las páginas de la primera lista', async () => {
    servidor.porPagina = 2;
    servidor.productos = [...LISTA, unProducto(70), unProducto(71)];
    escribirVentasDeLa006({ cola: colaDe(3, GASEOSA) });
    const soltar = servidor.retener('vender');
    await abrirPantalla(DE_NUEVO);
    expect(verCatalogo()).toMatchObject({ completo: true, bajando: false });
    expect(verCatalogo().productos).toHaveLength(5);
    const nueva = await vender1(LECHE);
    soltar('normal');
    await hastaVaciar();
    expect(guardadas()).toEqual([...colaDe(3, GASEOSA).map((v) => v.id), nueva]);
    expect([seVe(GASEOSA)?.stock, seVe(LECHE)?.stock]).toEqual([597, 23]);
  });

  it('una que ya había entrado sin que el celular lo supiera queda restada una vez al contestar', async () => {
    await abrirPantalla();
    // La primera entra, pero su respuesta se pierde; después no hay señal.
    servidor.responder('vender', 'se_pierde');
    await vender1(LECHE);
    servidor.cortado = true;
    await vender1(LECHE);
    await vender1(LECHE);
    expect(servidor.producto(LECHE.id).stock).toBe(23);
    expect(pendientes()).toHaveLength(3);
    await salir();
    servidor.cortado = false;

    const soltar = servidor.retener('vender');
    await abrirPantalla(DE_NUEVO);
    // Se ve sin esperar. Hasta que contesten puede estar restada dos veces: se acepta.
    expect(seVe(LECHE)).toBeDefined();
    expect(verCatalogo().completo).toBe(true);
    soltar('normal');
    await hastaVaciar();
    expect(servidor.producto(LECHE.id).stock).toBe(21);
    expect(seVe(LECHE)?.stock).toBe(21);
    expect(servidor.ventas()).toHaveLength(3);
  });

  it('las demás listas siguen esperando al envío', async () => {
    escribirVentasDeLa006({ cola: colaDe(3, GASEOSA) });
    const soltar = servidor.retener('vender');
    await abrirPantalla(DE_NUEVO);
    expect(verCatalogo().productos).toHaveLength(3);
    servidor.otroCelular(unProducto(72));
    void actualizarCatalogo();
    await avanzar(3_000);
    expect(servidor.de('listar_productos')).toHaveLength(2);
    expect(verCatalogo().productos).toHaveLength(3);
    soltar('normal');
    await hastaVaciar();
    expect(verCatalogo().productos).toHaveLength(4);
  });

  it('con la lista guardada de antes, la primera bajada también espera', async () => {
    escribirCatalogoAnterior(LISTA);
    escribirVentasDeLa006({ cola: colaDe(3, GASEOSA) });
    servidor.otroCelular(unProducto(72));
    const soltar = servidor.retener('vender');
    await abrirPantalla();
    expect(verCatalogo().productos).toHaveLength(3);
    // Lo que ya tenía se ve, con lo vendido restado.
    expect(seVe(GASEOSA)?.stock).toBe(597);
    soltar('normal');
    await hastaVaciar();
    expect(verCatalogo().productos).toHaveLength(4);
  });
});
