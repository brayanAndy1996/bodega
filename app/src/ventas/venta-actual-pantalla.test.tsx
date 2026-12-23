// 05b Venta actual (spec 006, CA-18, CA-19 y CA-20; valores.md, «Avisos de la venta actual»).
import { screen } from 'expo-router/testing-library';

import { avanzar, nombresTocables, prepararCelular, tocable } from '../acceso/tests/apoyo';
import { unProducto } from '../productos/tests/datos';
import { AVISO_DE_STOCK, AVISO_DE_VENTA } from '../tests/valores-venta';
import {
  abrirInicio,
  boton,
  botones,
  cantidadDe,
  confirmar,
  escribirCantidad,
  irAVenta,
  leido,
  lineas,
  pulsar,
  seLee,
  vender,
  venta,
} from './tests/pantallas';
import { CO_01, GASEOSA, LECHE, PAN, sueltas, TIENDA, VELA } from './tests/ventas';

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

async function abrirVenta(...que: Parameters<typeof vender>) {
  const app = await abrirInicio(servidor);
  await vender(...(que.length ? que : CO_01));
  await irAVenta();
  return app;
}

const total = (monto: string) => seLee(`Total ${monto}`);
const cobrar = () => boton('Cobrar');

describe('05b · lo que se ve', () => {
  it('las líneas en el orden en que entraron, el total y los botones', async () => {
    await abrirVenta();
    await seLee('Venta actual', LECHE.nombre, 'S/ 4.50 c/u', 'S/ 3.00 c/u', 'S/ 9.00');
    await seLee('S/ 0.30 c/u', 'S/ 1.50');
    await total('S/ 15.00');
    const todo = leido();
    const orden = [LECHE, GASEOSA, PAN].map((p) => todo.indexOf(p.nombre));
    expect(orden).toEqual([...orden].sort((a, b) => a - b));
    expect([LECHE, GASEOSA, PAN].map((p) => cantidadDe(p.nombre))).toEqual(['1', '3', '5']);
    for (const nombre of ['Volver', 'Vaciar', 'Agregar otro producto', 'Cobrar']) {
      await tocable(nombre);
    }
    await tocable(`Quitar ${LECHE.nombre}`);
    expect(botones(`Quitar uno de ${LECHE.nombre}`)).toEqual([]);
    await tocable(`Quitar uno de ${GASEOSA.nombre}`);
    for (const p of [LECHE, GASEOSA, PAN]) await tocable(`Agregar uno de ${p.nombre}`);
    // Sin barra: lo que se usa cobrando queda abajo.
    for (const nombre of ['Inicio', 'Productos', 'Ajustes']) {
      expect(nombresTocables()).not.toContain(nombre);
    }
  });

  it('el total es el exacto, sin el redondeo del efectivo', async () => {
    await abrirInicio(servidor, [unProducto(72, { nombre: 'Caramelo surtido', precio: 237 })]);
    await vender([unProducto(72, { nombre: 'Caramelo surtido', precio: 237 }), 1]);
    await irAVenta();
    await total('S/ 2.37');
  });

  it('«Volver» regresa a la pantalla de antes', async () => {
    const app = await abrirVenta();
    await pulsar('Volver');
    expect(app.getPathname()).toBe('/inicio');
  });

  it('«Agregar otro producto» lleva a Inicio y la venta sigue', async () => {
    const app = await abrirVenta();
    await pulsar('Agregar otro producto');
    expect(app.getPathname()).toBe('/inicio');
    await boton(/^Ver venta · S\/\s15\.00$/);
  });
});

describe('CA-18 · la cantidad', () => {
  it('«+» y «−» cambian la línea y el total', async () => {
    await abrirVenta();
    await pulsar(`Agregar uno de ${GASEOSA.nombre}`);
    await total('S/ 18.00');
    expect(cantidadDe(GASEOSA.nombre)).toBe('4');
    await pulsar(`Quitar uno de ${PAN.nombre}`);
    await total('S/ 17.70');
  });

  it('en 1, el tacho quita la línea; sin ninguna, la venta está vacía', async () => {
    const app = await abrirVenta([LECHE, 1], [VELA, 2]);
    await pulsar(`Quitar ${LECHE.nombre}`);
    expect(lineas()).toEqual([[VELA.nombre, 2]]);
    await pulsar(`Quitar uno de ${VELA.nombre}`);
    await pulsar(`Quitar ${VELA.nombre}`);
    await seLee('Tu venta está vacía.', 'Escanea o busca lo que se lleva tu cliente.');
    expect(botones('Cobrar')).toEqual([]);
    expect(botones('Vaciar')).toEqual([]);
    await pulsar('Escanear');
    expect(app.getPathname()).toBe('/escanear');
  });

  it('se escribe', async () => {
    await abrirVenta();
    await escribirCantidad(GASEOSA.nombre, '12');
    expect(lineas()[1]).toEqual([GASEOSA.nombre, 12]);
    await total('S/ 42.00');
    expect(cantidadDe(GASEOSA.nombre)).toBe('12');
  });

  it.each(['1.5', '1,5', '-3', '2 3', 'abc'])('«%s» no sirve: lo dice y queda la que había', async (mal) => {
    await abrirVenta();
    await escribirCantidad(GASEOSA.nombre, mal);
    await seLee(AVISO_DE_VENTA.cantidadMal);
    expect(lineas()[1]).toEqual([GASEOSA.nombre, 3]);
    await total('S/ 15.00');
  });

  it.each(['', '0'])('«%s» vuelve a la que había, sin quitar la línea', async (nada) => {
    await abrirVenta();
    await escribirCantidad(GASEOSA.nombre, nada);
    await avanzar(300);
    expect(lineas()[1]).toEqual([GASEOSA.nombre, 3]);
    expect(cantidadDe(GASEOSA.nombre)).toBe('3');
    await total('S/ 15.00');
  });

  it.each(['10000', '999999999'])('escribir %s pasa el tope: no cambia y lo dice', async (mucho) => {
    await abrirVenta();
    await escribirCantidad(GASEOSA.nombre, mucho);
    await seLee(AVISO_DE_VENTA.topeCantidad);
    expect(lineas()[1]).toEqual([GASEOSA.nombre, 3]);
  });

  it('9999 se puede; uno más con «+», no', async () => {
    await abrirVenta([VELA, 1]);
    await escribirCantidad(VELA.nombre, '9999');
    expect(lineas()).toEqual([[VELA.nombre, 9_999]]);
    await total('S/ 9999.00');
    await pulsar(`Agregar uno de ${VELA.nombre}`);
    await seLee(AVISO_DE_VENTA.topeCantidad);
    expect(lineas()).toEqual([[VELA.nombre, 9_999]]);
  });

  it('el monto no pasa de S/ 999999.99: no cambia y lo dice', async () => {
    const caro = unProducto(73, { nombre: 'Producto carísimo', precio: 9_999_999 });
    await abrirInicio(servidor, [caro]);
    await vender([caro, 10]);
    await irAVenta();
    await pulsar(`Agregar uno de ${caro.nombre}`);
    await seLee(AVISO_DE_VENTA.topeTotal);
    expect(lineas()).toEqual([[caro.nombre, 10]]);
    await total('S/ 999999.90');
    await escribirCantidad(caro.nombre, '11');
    expect(lineas()).toEqual([[caro.nombre, 10]]);
  });
});

describe('CA-18 · «Vaciar» pregunta antes', () => {
  it('«No» deja todo como estaba', async () => {
    await abrirVenta();
    await pulsar('Vaciar');
    await seLee('¿Vaciar la venta?');
    await tocable('Sí, vaciar');
    expect(botones('Cobrar')).toEqual([]);
    await pulsar('No');
    expect(screen.queryByText('¿Vaciar la venta?')).toBeNull();
    await total('S/ 15.00');
    await cobrar();
    expect(lineas()).toHaveLength(3);
  });

  it('«Sí, vaciar» la vacía', async () => {
    const app = await abrirVenta();
    await pulsar('Vaciar');
    await pulsar('Sí, vaciar');
    expect(lineas()).toEqual([]);
    await seLee('Tu venta está vacía.');
    expect(app.getPathname()).toBe('/venta');
    await tocable('Escanear');
  });
});

describe('CA-19 · el precio cambia con la venta abierta', () => {
  const aviso = (precio: string) => `Ahora cuesta ${precio}. Toca aquí para cambiarlo.`;

  it.each([
    [500, 'S/ 5.00', 'S/ 15.50'],
    [400, 'S/ 4.00', 'S/ 14.50'],
  ])('a %i céntimos: el total no se mueve solo; al tocar el aviso, sí', async (precio, escrito, nuevo) => {
    await abrirVenta();
    expect(screen.queryByText(/Ahora cuesta/)).toBeNull();
    servidor.otroCelular({ id: LECHE.id, precio });
    await avanzar(31_000);
    await seLee(aviso(escrito), 'S/ 4.50 c/u');
    await total('S/ 15.00');
    await pulsar(aviso(escrito));
    await total(nuevo);
    await seLee(`${escrito} c/u`);
    expect(screen.queryByText(/Ahora cuesta/)).toBeNull();
    expect(sueltas(venta().lineas)[0]!.precio).toBe(precio);
  });

  it('sin tocar el aviso se cobra el de antes', async () => {
    await abrirVenta();
    servidor.otroCelular({ id: LECHE.id, precio: 500 });
    await avanzar(31_000);
    await pulsar('Cobrar');
    await confirmar();
    expect(servidor.ventas()).toMatchObject([{ total: 1500, datos: { total: 1500 } }]);
  });

  it('si pasó a kilo, lo dice y «Cobrar» queda apagado hasta quitarlo', async () => {
    const app = await abrirVenta();
    servidor.otroCelular({ id: LECHE.id, se_vende_por: 'kilo' });
    await avanzar(31_000);
    await seLee(AVISO_DE_VENTA.pasoAKilo);
    // Junto al botón también: en un celular bajo, la línea puede no estar a la vista.
    await seLee(`Para cobrar, quita ${LECHE.nombre}: ahora se vende por kilo.`);
    expect(await cobrar()).toBeDisabled();
    await pulsar('Cobrar');
    expect(app.getPathname()).toBe('/venta');
    await pulsar(`Quitar ${LECHE.nombre}`);
    expect(await cobrar()).toBeEnabled();
    expect(screen.queryByText(AVISO_DE_VENTA.pasoAKilo)).toBeNull();
    expect(leido()).not.toMatch(/Para cobrar, quita/);
    await total('S/ 10.50');
  });
});

describe('CA-20 · el aviso de stock bajo la línea', () => {
  it.each(AVISO_DE_STOCK)(
    'stock $stock (contado: $contado), se llevan $lleva: $aviso',
    async ({ stock, contado, lleva, aviso }) => {
      const p = unProducto(71, { nombre: 'Producto de la tabla', precio: 100, stock, contado });
      await abrirInicio(servidor, [p]);
      await vender([p, lleva]);
      await irAVenta();
      if (aviso) await seLee(aviso);
      else expect(leido()).not.toMatch(/Puedes venderlo igual/);
      expect(await cobrar()).toBeEnabled();
    },
  );

  it('usa el stock que se ve, con la tabla completa de TIENDA sin avisos', async () => {
    await abrirInicio(servidor, TIENDA);
    await vender(...CO_01);
    await irAVenta();
    expect(leido()).not.toMatch(/Puedes venderlo igual/);
  });
});
