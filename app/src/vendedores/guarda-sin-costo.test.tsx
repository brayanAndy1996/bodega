// CA-16 (spec 023) · lo que un vendedor guarda sale por las rutas de todos y sin ningún campo del costo:
// «Producto nuevo», «Editar» y «Llegó mercadería» (contrato/valores.md, «Lo que no ve un vendedor»;
// docs/diseno 11i y 12e).
import { screen } from 'expo-router/testing-library';

import {
  avanzar,
  escribir,
  escrito,
  MENSAJE,
  prepararCelular,
  tocar,
} from '../acceso/tests/apoyo';
import { VENCIDA } from '../acceso/tests/plan';
import { EL_28, LOS_VENDEDORES } from '../acceso/tests/vendedores';
import { cerrarApp } from '../productos/tests/catalogo';
import { elegir } from '../productos/tests/pantallas';
import {
  cuerpoDe,
  enviar,
  escribirCuanto,
  idDeRuta,
  perderRespuesta,
  seLeen,
  TXT,
} from '../productos/tests/stock';
import { diceEnOrden, hayBoton, noDice } from '../ventas/tests/anular';
import { pulsar, seLee } from '../ventas/tests/pantallas';
import { irA, LECHE, PAPA_3, TIENDA_POR_KILO } from '../ventas/tests/ventas';
import { abrirComoDueno, abrirComoVendedor, type Servidor } from './tests/apoyo';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: Servidor;
beforeEach(() => {
  jest.useFakeTimers();
  irA(EL_28);
  servidor = prepararCelular();
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

beforeEach(() => {
  servidor.vendedores = LOS_VENDEDORES;
  servidor.productos = TIENDA_POR_KILO;
  servidor.ponerCosto(LECHE.id, 380, 1);
});
const abrir = (ruta: string) => abrirComoVendedor(servidor, ruta);
const nadaDelDueno = () => expect(servidor.delDueno()).toEqual([]);

describe('«Producto nuevo»', () => {
  it('se guarda por `/v1/productos/`, sin costo, y abre su detalle', async () => {
    const app = await abrir('/producto/nuevo');
    diceEnOrden('Producto nuevo', 'Nombre', 'Precio de venta', '¿Cuántos tienes ahora?');
    expect(screen.queryAllByLabelText('Te costó').length).toBe(0);
    await escribir('Nombre', 'Galleta inventada');
    await escribir('Precio de venta', '4.50');
    noDice('Ganas', 'ganas', 'costó');
    await escribir('¿Cuántos tienes ahora?', '24');
    await tocar('Guardar producto');
    await avanzar(500);
    const pedidos = servidor.de('guardar_producto');
    expect(pedidos.map(cuerpoDe)).toEqual([
      { nombre: 'Galleta inventada', se_vende_por: 'unidad', precio: 450, stock: 24 },
    ]);
    expect(pedidos[0]!.ruta).toMatch(/^\/v1\/productos\//);
    expect(app.getPathname()).toBe(`/producto/${idDeRuta(pedidos[0]!)}`);
    await seLee('Listo. Guardamos tu producto.', 'Galleta inventada');
    await seLeen('24', 'en stock');
    nadaDelDueno();
  });

  it('sin respuesta, otro toque no lo repite', async () => {
    await abrir('/producto/nuevo');
    await escribir('Nombre', 'Galleta inventada');
    await escribir('Precio de venta', '4.50');
    perderRespuesta('/v1/productos/');
    await tocar('Guardar producto');
    await avanzar(4000);
    await seLee('Toca «Guardar producto» otra vez: no se va a repetir.');
    await tocar('Guardar producto');
    await avanzar(500);
    const ids = servidor.de('guardar_producto').map(idDeRuta);
    expect([ids.length, new Set(ids).size]).toEqual([2, 1]);
    expect(servidor.productos).toHaveLength(TIENDA_POR_KILO.length + 1);
    nadaDelDueno();
  });
});

describe('«Editar»', () => {
  it('cambia el precio por `/v1/productos/`, con su edición, y el costo queda como estaba', async () => {
    const app = await abrir(`/editar/${LECHE.id}`);
    expect(await escrito('Nombre')).toBe(LECHE.nombre);
    expect(screen.queryAllByLabelText('Te costó').length).toBe(0);
    noDice('Ganas', 'costó', TXT.noPudimosVerCosto);
    await escribir('Precio de venta', '4.80');
    await tocar('Guardar producto');
    await avanzar(500);
    const [pedido, ...otros] = servidor.de('guardar_producto');
    expect(otros).toEqual([]);
    expect(pedido!.ruta).toBe(`/v1/productos/${LECHE.id}`);
    expect(cuerpoDe(pedido!)).toEqual({
      nombre: LECHE.nombre, codigo: LECHE.codigo, se_vende_por: 'unidad', precio: 480, edicion: 1,
    });
    expect(app.getPathname()).toBe(`/producto/${LECHE.id}`);
    await seLee('S/ 4.80');
    expect(servidor.producto(LECHE.id).precio).toBe(480);
    expect(servidor.costo(LECHE.id)).toEqual({ pagado: 380, cantidad: 1 });
    nadaDelDueno();
  });

  it('si otro lo cambió mientras escribía, lo dice, y otro toque lo guarda', async () => {
    await abrir(`/editar/${LECHE.id}`);
    await escribir('Precio de venta', '4.80');
    servidor.otroCelular({ id: LECHE.id, precio: 460 });
    await tocar('Guardar producto');
    await avanzar(500);
    await seLee(MENSAJE.productoCambiado);
    await tocar('Guardar producto');
    await avanzar(500);
    expect(servidor.producto(LECHE.id).precio).toBe(480);
    nadaDelDueno();
  });

  it('pasarlo a kilo tampoco habla del costo', async () => {
    await abrir(`/editar/${LECHE.id}`);
    await elegir('Por kilo');
    noDice('cuesta', 'costó', 'Ganas');
    await tocar('Guardar producto');
    await avanzar(500);
    expect(servidor.producto(LECHE.id).se_vende_por).toBe('kilo');
    nadaDelDueno();
  });
});

describe('«Llegó mercadería»', () => {
  it('cuánto, cuándo vence y el precio: se guarda por `/v1/llegadas/`, y el stock sube', async () => {
    const app = await abrir(`/llegada/${LECHE.id}`);
    diceEnOrden('Llegó mercadería', '¿Cuánto llegó?', '¿Cuándo vence lo que llegó?', 'Precio de venta');
    noDice('pagaste', 'compraste', 'cuánto ganas', 'te costaba');
    await escribirCuanto('10');
    await escribir('Precio de venta', '4.80');
    for (const [casilla, que] of [['Día', '10'], ['Mes', '1'], ['Año', '27']] as const) {
      await escribir(casilla, que);
    }
    noDice('pagaste', 'costó', 'ganas');
    await enviar();
    await avanzar(500);
    const [pedido, ...otros] = servidor.de('recibir_mercaderia');
    expect(otros).toEqual([]);
    expect(pedido!.ruta).toMatch(/^\/v1\/llegadas\//);
    expect(cuerpoDe(pedido!)).toEqual({
      producto_id: LECHE.id, se_vende_por: 'unidad', cantidad: 10, precio: 480, vence: '2027-01-10',
    });
    expect(servidor.producto(LECHE.id)).toMatchObject({ stock: 34, precio: 480 });
    if (app.getPathname() === `/producto/${LECHE.id}`) await seLeen('34', 'en stock');
    nadaDelDueno();
  });

  it('por kilo, y sin tocar el precio: no viaja', async () => {
    await abrir(`/llegada/${PAPA_3.id}`);
    await escribirCuanto('2.5');
    await enviar();
    expect(servidor.de('recibir_mercaderia').map(cuerpoDe)).toEqual([
      { producto_id: PAPA_3.id, se_vende_por: 'kilo', cantidad: 2500 },
    ]);
    expect(servidor.producto(PAPA_3.id).stock).toBe(5500);
    nadaDelDueno();
  });

  it('sin respuesta, repetirla no suma otra vez', async () => {
    await abrir(`/llegada/${LECHE.id}`);
    await escribirCuanto('10');
    perderRespuesta('/v1/llegadas/');
    await enviar();
    await avanzar(4000);
    await seLee(TXT.sinRespuesta);
    await enviar();
    await avanzar(500);
    const ids = servidor.de('recibir_mercaderia').map(idDeRuta);
    expect([ids.length, new Set(ids).size]).toEqual([2, 1]);
    expect(servidor.producto(LECHE.id).stock).toBe(34);
    nadaDelDueno();
  });

  it('si ahora se vende de otra forma, lo dice y no suma', async () => {
    await abrir(`/llegada/${LECHE.id}`);
    await escribirCuanto('10');
    servidor.otroCelular({ id: LECHE.id, se_vende_por: 'kilo' });
    await enviar();
    await avanzar(500);
    await seLee(MENSAJE.formaCambiada);
    expect(servidor.movimientos(LECHE.id).filter((m) => m.tipo === 'llegada')).toEqual([]);
    nadaDelDueno();
  });
});

it('en «Solo ver» tampoco se piden rutas del dueño, y los botones siguen apagados', async () => {
  servidor.vence(VENCIDA);
  await abrir('/producto/nuevo');
  await seLee('En «Solo ver» no se puede anotar.');
  await pulsar('Guardar producto');
  expect(servidor.de('guardar_producto')).toEqual([]);
  nadaDelDueno();
});

it('el dueño sigue guardando con su costo, por sus rutas', async () => {
  await abrirComoDueno(servidor, { ruta: `/llegada/${LECHE.id}` });
  await escribirCuanto('10');
  await escribir('¿Cuánto pagaste por todo? (opcional)', '42.00');
  await enviar();
  expect(servidor.de('recibir_mercaderia')).toEqual([]);
  expect(servidor.de('recibir_mercaderia_dueno')).toHaveLength(1);
  expect(servidor.costo(LECHE.id)).toEqual({ pagado: 4200, cantidad: 10 });
  expect(hayBoton('Volver')).toBe(true);
});
