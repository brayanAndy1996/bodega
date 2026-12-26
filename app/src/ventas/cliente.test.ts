// `vender` (spec 006, plan.md, «Contratos»; contrato/valores.md). Primero, lo que envía y entrega.
// Después, las reglas de la venta contra el servidor simulado, del que dependen las demás pruebas.
import { type DatosVenta, type Producto, vender } from '@mi-bodega/cliente';

import {
  error,
  expuestoEnAlgunLado,
  MENSAJE,
  prepararCelular,
  type Respuesta,
  TOKEN,
  uuid,
} from '../acceso/tests/apoyo';
import { unProducto } from '../productos/tests/datos';
import { efectivo, enviada, GASEOSA, LECHE, PAN, TARJETA, TIENDA, YAPE } from './tests/ventas';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

const URL_BASE = 'http://servidor.prueba';
const ID = uuid(123);
const AHORA = Date.parse('2026-12-22T15:52:00Z');
const MINUTO = 60_000;

/** CO-01 por unidad, de hace 10 minutos. */
const CO_01: DatosVenta = {
  lineas: [enviada(LECHE, 1), enviada(GASEOSA, 3), enviada(PAN, 5)],
  pago: efectivo(2000),
  total: 1500,
  hora: AHORA - 10 * MINUTO,
  reloj: AHORA,
};
const vende = (cambios: Partial<DatosVenta> = {}, id = ID) =>
  vender(URL_BASE, TOKEN, id, { ...CO_01, ...cambios });

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  jest.useFakeTimers();
  jest.setSystemTime(AHORA);
  servidor = prepararCelular();
  servidor.productos = TIENDA;
});
afterEach(() => {
  expect(servidor.violaciones).toEqual([]);
  expect(expuestoEnAlgunLado(TOKEN)).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const guardada = (productos: unknown[] = [LECHE]) => ({ id: ID, total: 1500, productos });

describe('vender', () => {
  it.each<[string, Partial<DatosVenta>]>([
    ['en efectivo', {}],
    ['con Yape', { pago: YAPE }],
    ['con tarjeta', { pago: TARJETA }],
  ])('CA-25 · %s envía esos datos al identificador, con el token', async (_, cambios) => {
    servidor.responder('vender', { status: 201, cuerpo: guardada() });
    await expect(vende(cambios)).resolves.toMatchObject({ estado: 'listo', datos: guardada() });
    expect(servidor.pedidos).toHaveLength(1);
    expect(servidor.pedidos[0]).toMatchObject({
      metodo: 'PUT',
      url: `${URL_BASE}/v1/ventas/${ID}`,
      autorizacion: `Bearer ${TOKEN}`,
    });
    expect(servidor.pedidos[0]!.cuerpo).toStrictEqual({ ...CO_01, ...cambios });
  });

  it.each([200, 201])('CA-25 · con %i entrega la venta', async (status) => {
    servidor.responder('vender', { status, cuerpo: guardada([LECHE, GASEOSA]) });
    await expect(vende()).resolves.toMatchObject({
      estado: 'listo',
      datos: guardada([LECHE, GASEOSA]),
    });
  });

  it.each<[number, string, string]>([
    [400, 'pedido_invalido', 'La app envió algo que el servidor no entiende. Actualiza la app.'],
    [401, 'sesion_cerrada', MENSAJE.sesionCerrada],
    [404, 'producto_no_existe', MENSAJE.productoNoExiste],
    [409, 'venta_ya_guardada', MENSAJE.ventaYaGuardada],
    [422, 'venta_invalida', MENSAJE.ventaInvalida],
    [503, 'no_disponible', MENSAJE.noDisponible],
  ])('CA-28 · %i %s da «rechazado» con su mensaje', async (status, codigo, mensaje) => {
    servidor.responder('vender', error(status, codigo, mensaje));
    await expect(vende()).resolves.toStrictEqual({ estado: 'rechazado', codigo, mensaje });
  });

  it.each<[string, Respuesta]>([
    ['una página web con 200', { status: 200, texto: '<html></html>' }],
    ['un 500 sin formato', { status: 500, texto: 'error' }],
    ['un 502 de otro servidor', { status: 502, texto: '<html></html>' }],
    ['un 204', { status: 204 }],
    ['una venta sin `id`', { status: 201, cuerpo: { ...guardada(), id: undefined } }],
    ['una venta sin total', { status: 201, cuerpo: { ...guardada(), total: undefined } }],
    ['un total en texto', { status: 201, cuerpo: { ...guardada(), total: '1500' } }],
    ['una venta sin productos', { status: 201, cuerpo: { ...guardada(), productos: undefined } }],
    ['un producto a medias', { status: 201, cuerpo: guardada([{ ...LECHE, stock: undefined }]) }],
  ])('CA-32 · %s da «inesperada» y no lanza', async (_, respuesta) => {
    servidor.responder('vender', respuesta);
    await expect(vende()).resolves.toEqual({ estado: 'inesperada' });
  });

  it('014, CA-20 · un código que no está en el contrato vale como `venta_invalida`, con su mensaje', async () => {
    servidor.responder('vender', error(418, 'soy_una_tetera', 'No'));
    await expect(vende()).resolves.toStrictEqual({
      estado: 'rechazado',
      codigo: 'venta_invalida',
      mensaje: 'No',
    });
  });

  it('CA-25 · sin red da «sin_conexion» y no lanza', async () => {
    servidor.responder('vender', 'sin_conexion');
    await expect(vende()).resolves.toEqual({ estado: 'sin_conexion' });
  });

  it('CA-25 · espera 10 segundos y no más', async () => {
    servidor.responder('vender', 'colgado');
    let resultado: unknown = 'esperando';
    void vende().then((r) => {
      resultado = r;
    });
    await jest.advanceTimersByTimeAsync(9_999);
    expect(resultado).toBe('esperando');
    await jest.advanceTimersByTimeAsync(1);
    expect(resultado).toEqual({ estado: 'sin_conexion' });
  });
});

// ---------------------------------------------------------------- las reglas, de punta a punta

describe('el servidor simulado sigue «Al llegar»', () => {
  const stock = (p: Producto) => servidor.producto(p.id).stock;

  async function lista(cambios: Partial<DatosVenta> = {}, id = ID) {
    const resultado = await vende(cambios, id);
    if (resultado.estado !== 'listo') throw new Error(JSON.stringify(resultado));
    return resultado.datos;
  }

  it('CO-01 por unidad: S/ 15.00, y cada producto baja lo suyo', async () => {
    const datos = await lista();
    expect(datos).toMatchObject({ id: ID, total: 1500 });
    expect(datos.productos.map((p) => [p.id, p.stock])).toEqual([
      [LECHE.id, 23],
      [GASEOSA.id, 21],
      [PAN.id, 41],
    ]);
    // Vender no toca lo demás, y sube la versión para que lo vean los otros celulares.
    const { version, ...igual } = servidor.producto(LECHE.id);
    expect(version).toBeGreaterThan(LECHE.version);
    expect({ ...igual, stock: 24, version: LECHE.version }).toEqual(LECHE);
    expect(servidor.movimientos(LECHE.id)).toMatchObject([{ tipo: 'venta', venta: ID, cantidad: -1 }]);
    expect(servidor.ventas()).toMatchObject([{ marcas: [], hora: CO_01.hora }]);
  });

  it('CO-09 · repetida con otro `reloj` entrega lo de ahora y no resta otra vez', async () => {
    await lista();
    servidor.otroCelularVende(LECHE.id, 3);
    const datos = await lista({ reloj: AHORA + 5 * MINUTO });
    expect(datos.total).toBe(1500);
    expect(datos.productos[0]!.stock).toBe(20);
    expect(servidor.ventas()).toHaveLength(2);
  });

  it.each<[string, Partial<DatosVenta>]>([
    ['otra cantidad', { lineas: [enviada(LECHE, 2), ...CO_01.lineas.slice(1)] }],
    ['otro precio', { lineas: [enviada(LECHE, 1, 500), ...CO_01.lineas.slice(1)] }],
    ['otro orden', { lineas: [...CO_01.lineas].reverse() }],
    ['una línea menos', { lineas: CO_01.lineas.slice(1) }],
    ['otro medio', { pago: YAPE }],
    ['otro pago', { pago: efectivo(5000) }],
    ['otro total', { total: 1490 }],
    ['otra hora', { hora: CO_01.hora + 1 }],
  ])('CA-3 · el mismo identificador con %s: 409, y vale la primera', async (_, cambios) => {
    await lista();
    const antes = servidor.ventas();
    await expect(vende(cambios)).resolves.toMatchObject({
      estado: 'rechazado',
      codigo: 'venta_ya_guardada',
    });
    expect(servidor.ventas()).toEqual(antes);
    expect(stock(LECHE)).toBe(23);
  });

  it('CO-08 · sin stock se vende igual y queda bajo cero', async () => {
    servidor.productos = [{ ...LECHE, stock: 0, precio: 560 }];
    const datos = await lista({ lineas: [enviada(LECHE, 2, 560)], pago: YAPE, total: 1120 });
    expect(datos.productos[0]).toMatchObject({ stock: -2, contado: true });
    expect(servidor.ventas()[0]!.marcas).toEqual([]);
  });

  it('CO-02 · el efectivo baja a la decena de céntimos', async () => {
    const una = { lineas: [enviada(LECHE, 1, 237)], pago: efectivo(300), total: 230 };
    servidor.productos = [{ ...LECHE, precio: 237 }];
    expect((await lista(una)).total).toBe(230);
    expect((await lista({ ...una, pago: YAPE, total: 237 }, uuid(124))).total).toBe(237);
    expect(servidor.ventas()).toMatchObject([
      { redondeo: 7, marcas: [] },
      { redondeo: 0, marcas: [] },
    ]);
  });

  it('CA-5 · entra marcada, y vale el total del servidor', async () => {
    servidor.otroCelular({ id: LECHE.id, precio: 500 });
    servidor.otroCelular({ id: GASEOSA.id, se_vende_por: 'kilo' });
    const datos = await lista({ total: 100, reloj: AHORA - 60 * MINUTO, hora: AHORA - 70 * MINUTO });
    expect(datos.total).toBe(1500);
    expect(servidor.ventas()).toMatchObject([
      {
        marcas: ['total_distinto', 'precio_distinto', 'forma_cambiada', 'hora_corregida'],
        hora: AHORA - 10 * MINUTO,
      },
    ]);
    expect(stock(GASEOSA)).toBe(0);
  });

  it('CA-8 · nunca queda en el futuro', async () => {
    await lista({ hora: AHORA + 5 * MINUTO, reloj: AHORA });
    expect(servidor.ventas()[0]!.hora).toBe(AHORA);
  });

  it('CA-6 · con un producto que no está no guarda nada', async () => {
    const lineas = [enviada(LECHE, 1), enviada(unProducto(999), 1)];
    await expect(vende({ lineas, total: 1549 })).resolves.toMatchObject({
      codigo: 'producto_no_existe',
    });
    expect(servidor.ventas()).toEqual([]);
    expect(stock(LECHE)).toBe(24);
  });

  it('CA-22 · S/ 0.05 en efectivo no se guarda; con Yape, sí', async () => {
    servidor.productos = [{ ...LECHE, precio: 5 }];
    const una = { lineas: [enviada(LECHE, 1, 5)], total: 5 };
    await expect(vende(una)).resolves.toMatchObject({ codigo: 'venta_invalida' });
    expect((await lista({ ...una, pago: YAPE })).total).toBe(5);
  });

  it('CA-32 · da 503 a una sola venta, y a las demás no', async () => {
    servidor.trabadas.add(ID);
    await expect(vende()).resolves.toMatchObject({ codigo: 'no_disponible' });
    await lista({}, uuid(124));
    await expect(vende()).resolves.toMatchObject({ codigo: 'no_disponible' });
    servidor.trabadas.delete(ID);
    await lista();
    expect(servidor.enviadas()).toEqual([ID, uuid(124), ID, ID]);
    expect(servidor.ventas()).toHaveLength(2);
  });

  it('CA-24 · puede guardarla y que la respuesta se pierda', async () => {
    servidor.responder('vender', 'se_pierde');
    await expect(vende()).resolves.toEqual({ estado: 'sin_conexion' });
    expect(servidor.ventas()).toHaveLength(1);
    expect((await lista()).productos[0]!.stock).toBe(23);
    expect(servidor.ventas()).toHaveLength(1);
  });

  it('nota lo que no cumple el contrato', async () => {
    const mal = { ...CO_01, sobra: 1, lineas: [{ ...enviada(LECHE, 0), nombre: 'Leche' }] };
    await vende({ ...mal, pago: { ...YAPE, paga_con: 5 } as unknown as typeof YAPE });
    const juntas = servidor.violaciones.join('\n');
    for (const falla of [/sobra/, /línea 1: campos/, /línea 1: cantidad/, /pago: campos/]) {
      expect(juntas).toMatch(falla);
    }
    servidor.violaciones.length = 0;
  });
});
