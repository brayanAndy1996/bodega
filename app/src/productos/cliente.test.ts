// `bajarProductos` y `guardarProducto` (spec 004, plan.md, «Contratos»).
import { bajarProductos, type DatosProducto, guardarProducto } from '@mi-bodega/cliente';

import {
  choque,
  error,
  expuestoEnAlgunLado,
  MENSAJE,
  prepararCelular,
  TOKEN,
  type Respuesta,
} from '../acceso/tests/apoyo';
import { GLORIA, idDeProducto, productos, unProducto } from './tests/datos';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

const URL_BASE = 'http://servidor.prueba';
const ID = idDeProducto(1);
const DATOS: DatosProducto = {
  codigo: '7751271021975',
  nombre: 'Leche Gloria 400 g',
  se_vende_por: 'unidad',
  precio: 450,
};
const bajar = (desde = 0) => bajarProductos(URL_BASE, TOKEN, desde);
const guardar = (datos: DatosProducto = DATOS) => guardarProducto(URL_BASE, TOKEN, ID, datos);
const LAS_DOS = { bajarProductos: () => bajar(), guardarProducto: () => guardar() };
type Cual = keyof typeof LAS_DOS;
const OPERACION = {
  bajarProductos: 'listar_productos',
  guardarProducto: 'guardar_producto',
} as const;

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  servidor = prepararCelular();
});
afterEach(() => {
  expect(servidor.violaciones).toEqual([]);
  expect(expuestoEnAlgunLado(TOKEN)).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

describe('bajarProductos', () => {
  it.each([0, 7, 9007199254740])('CA-13 · pide lo que cambió desde %i, con el token', async (desde) => {
    // 022: la lista dice además si la bodega está en «Solo ver».
    const datos = { productos: [], hay_mas: false, solo_ver: false };
    servidor.responder('listar_productos', { status: 200, cuerpo: datos });
    await expect(bajar(desde)).resolves.toEqual({ estado: 'listo', datos });
    expect(servidor.pedidos).toHaveLength(1);
    expect(servidor.pedidos[0]).toMatchObject({
      metodo: 'GET',
      ruta: '/v1/productos',
      autorizacion: `Bearer ${TOKEN}`,
      cuerpo: null,
    });
    expect(servidor.desdes()).toEqual([desde]);
  });

  it.each([true, false])('CA-13 · entrega los productos y «hay_mas» %s', async (hay_mas) => {
    const cuerpo = { productos: productos(2), hay_mas, solo_ver: false };
    servidor.responder('listar_productos', { status: 200, cuerpo });
    await expect(bajar()).resolves.toStrictEqual({ estado: 'listo', datos: cuerpo });
  });

  it.each<[string, unknown]>([
    ['sin «hay_mas»', { productos: [] }],
    ['con «hay_mas» en texto', { productos: [], hay_mas: 'no' }],
    ['con «productos» que no es lista', { productos: {}, hay_mas: false }],
    ['con un producto sin código', { productos: [{ ...GLORIA, codigo: undefined }], hay_mas: false }],
    ['con un producto sin versión', { productos: [{ ...GLORIA, version: undefined }], hay_mas: false }],
    ['con un producto sin edición', { productos: [{ ...GLORIA, edicion: undefined }], hay_mas: false }],
    ['con un precio en texto', { productos: [{ ...GLORIA, precio: '450' }], hay_mas: false }],
    ['con una versión en texto', { productos: [{ ...GLORIA, version: '1' }], hay_mas: false }],
  ])('CA-13 · una respuesta %s da «sin_conexion»', async (_, cuerpo) => {
    servidor.responder('listar_productos', { status: 200, cuerpo });
    await expect(bajar()).resolves.toEqual({ estado: 'sin_conexion' });
  });

  it.each<[number, string, string]>([
    [400, 'pedido_invalido', 'La app envió algo que el servidor no entiende. Actualiza la app.'],
    [401, 'sesion_cerrada', MENSAJE.sesionCerrada],
    [503, 'no_disponible', MENSAJE.noDisponible],
  ])('CA-13 · %i %s da «rechazado»', async (status, codigo, mensaje) => {
    servidor.responder('listar_productos', error(status, codigo, mensaje));
    await expect(bajar()).resolves.toStrictEqual({ estado: 'rechazado', codigo, mensaje });
  });
});

describe('guardarProducto', () => {
  it.each<[string, DatosProducto]>([
    ['nuevo con código', DATOS],
    ['nuevo sin código', { nombre: 'Pan francés', se_vende_por: 'unidad', precio: 30 }],
    ['editado', { ...DATOS, se_vende_por: 'kilo', edicion: 3 }],
  ])('CA-19 · %s: envía esos datos al identificador', async (_, datos) => {
    const quedo = unProducto(1);
    servidor.responder('guardar_producto', { status: 201, cuerpo: quedo });
    await expect(guardar(datos)).resolves.toStrictEqual({ estado: 'listo', datos: quedo });
    expect(servidor.pedidos).toHaveLength(1);
    expect(servidor.pedidos[0]).toMatchObject({
      metodo: 'PUT',
      url: `${URL_BASE}/v1/productos/${ID}`,
      autorizacion: `Bearer ${TOKEN}`,
    });
    expect(servidor.pedidos[0]!.cuerpo).toStrictEqual(datos);
  });

  it.each([200, 201])('CA-19 · con %i entrega el producto', async (status) => {
    servidor.responder('guardar_producto', { status, cuerpo: GLORIA });
    await expect(guardar()).resolves.toStrictEqual({ estado: 'listo', datos: GLORIA });
  });

  it.each([
    ['codigo_repetido', MENSAJE.codigoRepetido],
    ['producto_cambiado', MENSAJE.productoCambiado],
  ] as const)('CA-19 · 409 %s trae el producto que choca', async (codigo, mensaje) => {
    servidor.responder('guardar_producto', choque(codigo, GLORIA));
    await expect(guardar()).resolves.toStrictEqual({
      estado: 'rechazado',
      codigo,
      mensaje,
      producto: GLORIA,
    });
  });

  it.each<[string, unknown]>([
    ['sin producto', undefined],
    ['con un producto a medias', { id: ID, nombre: 'Leche' }],
  ])('CA-19 · un 409 %s no entrega ese producto', async (_, producto) => {
    servidor.responder('guardar_producto', choque('codigo_repetido', producto));
    const resultado = await guardar();
    expect(resultado.estado).not.toBe('listo');
    expect(resultado).not.toHaveProperty('producto');
  });

  it.each<[number, string, string]>([
    [401, 'sesion_cerrada', MENSAJE.sesionCerrada],
    [404, 'producto_no_existe', MENSAJE.productoNoExiste],
    [422, 'codigo_invalido', MENSAJE.codigoInvalido],
    [422, 'codigo_de_otra_tienda', MENSAJE.codigoDeOtraTienda],
    [422, 'nombre_de_producto_invalido', MENSAJE.nombreDeProductoInvalido],
    [422, 'precio_invalido', MENSAJE.precioInvalido],
    [503, 'no_disponible', MENSAJE.noDisponible],
  ])('CA-19 · %i %s da «rechazado», sin producto', async (status, codigo, mensaje) => {
    servidor.responder('guardar_producto', error(status, codigo, mensaje));
    await expect(guardar()).resolves.toStrictEqual({ estado: 'rechazado', codigo, mensaje });
  });

  it.each<[string, Respuesta]>([
    ['una página web con 200', { status: 200, texto: '<html></html>' }],
    ['un producto a medias', { status: 201, cuerpo: { id: ID, nombre: 'Leche' } }],
    ['un 204', { status: 204 }],
    ['un 500 sin formato', { status: 500, texto: 'error' }],
  ])('CA-19 · %s da «sin_conexion»', async (_, respuesta) => {
    servidor.responder('guardar_producto', respuesta);
    await expect(guardar()).resolves.toEqual({ estado: 'sin_conexion' });
  });
});

describe.each(Object.keys(LAS_DOS) as Cual[])('%s con mala señal', (cual) => {
  it('CA-19 · sin red da «sin_conexion» y no lanza', async () => {
    servidor.responder(OPERACION[cual], 'sin_conexion');
    await expect(LAS_DOS[cual]()).resolves.toEqual({ estado: 'sin_conexion' });
  });

  it('CA-19 · espera 10 segundos y no más', async () => {
    jest.useFakeTimers();
    servidor.responder(OPERACION[cual], 'colgado');
    let resultado: unknown = 'esperando';
    void LAS_DOS[cual]().then((r) => {
      resultado = r;
    });
    await jest.advanceTimersByTimeAsync(9_999);
    expect(resultado).toBe('esperando');
    await jest.advanceTimersByTimeAsync(1);
    expect(resultado).toEqual({ estado: 'sin_conexion' });
  });
});
