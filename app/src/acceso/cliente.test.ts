// El cliente de la API (plan 002, «Contratos»): lo usan las pantallas de CA-12 a CA-14.
// Y el de la 003 (plan 003, «Contratos»): `cambiarPin` y `esperaSegundos`, para CA-16 y CA-17.
import {
  cambiarPin,
  ingresar,
  listarProductos,
  registrarBodega,
  salir,
} from '@mi-bodega/cliente';

import {
  BODEGA,
  DISPOSITIVO,
  error,
  expuestoEnAlgunLado,
  LECHE,
  MENSAJE,
  OTRO_TOKEN,
  prepararCelular,
  TOKEN,
  type Operacion,
  type Respuesta,
} from './tests/apoyo';

const URL_BASE = 'http://servidor.prueba';
const PIN = '480216';
const registro = {
  nombre: 'Bodega inventada',
  celular: '900480317',
  pin: PIN,
  dispositivo: DISPOSITIVO,
};
const ingreso = { celular: '900480317', pin: PIN, dispositivo: DISPOSITIVO };
const sesion = { token: TOKEN, bodega: BODEGA };
const cambio = { actual: PIN, nuevo: '135790' };

// `guardarProducto` se prueba en `productos/cliente.test.ts`.
type DeAcceso = Exclude<Operacion, 'guardar_producto'>;
const llamadas: Record<DeAcceso, () => Promise<unknown>> = {
  registrar_bodega: () => registrarBodega(URL_BASE, BODEGA.id, registro),
  ingresar: () => ingresar(URL_BASE, ingreso),
  salir: () => salir(URL_BASE, TOKEN),
  cambiar_pin: () => cambiarPin(URL_BASE, TOKEN, cambio),
  listar_productos: () => listarProductos(URL_BASE, TOKEN),
};
const operaciones = Object.keys(llamadas) as DeAcceso[];

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  servidor = prepararCelular();
});
afterEach(() => {
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

describe('cada función hace el pedido del contrato', () => {
  it.each([201, 200])('CA-12 · registrarBodega con %i da la sesión', async (status) => {
    servidor.responder('registrar_bodega', { status, cuerpo: sesion });
    await expect(llamadas.registrar_bodega()).resolves.toEqual({ estado: 'listo', datos: sesion });
    expect(servidor.pedidos).toHaveLength(1);
    expect(servidor.pedidos[0]).toMatchObject({
      metodo: 'PUT',
      url: `${URL_BASE}/v1/bodegas/${BODEGA.id}`,
      autorizacion: null,
      cuerpo: registro,
    });
    expect(servidor.pedidos[0]!.cuerpo).toStrictEqual(registro);
  });

  it('CA-13 · ingresar envía celular, PIN y dispositivo', async () => {
    servidor.responder('ingresar', { status: 201, cuerpo: sesion });
    await expect(llamadas.ingresar()).resolves.toEqual({ estado: 'listo', datos: sesion });
    expect(servidor.pedidos).toHaveLength(1);
    expect(servidor.pedidos[0]).toMatchObject({
      metodo: 'POST',
      url: `${URL_BASE}/v1/sesiones`,
      autorizacion: null,
    });
    expect(servidor.pedidos[0]!.cuerpo).toStrictEqual(ingreso);
  });

  it('CA-13 · salir borra la sesión actual con su token', async () => {
    await expect(llamadas.salir()).resolves.toEqual({ estado: 'listo', datos: null });
    expect(servidor.pedidos).toHaveLength(1);
    expect(servidor.pedidos[0]).toMatchObject({
      metodo: 'DELETE',
      url: `${URL_BASE}/v1/sesiones/actual`,
      autorizacion: `Bearer ${TOKEN}`,
      cuerpo: null,
    });
  });

  it('CA-17 (003) · cambiarPin envía los dos PIN con el token; con 204 no trae datos', async () => {
    await expect(llamadas.cambiar_pin()).resolves.toEqual({ estado: 'listo', datos: null });
    expect(servidor.pedidos).toHaveLength(1);
    expect(servidor.pedidos[0]).toMatchObject({
      metodo: 'PUT',
      url: `${URL_BASE}/v1/pin`,
      autorizacion: `Bearer ${TOKEN}`,
    });
    expect(servidor.pedidos[0]!.cuerpo).toStrictEqual(cambio);
  });

  it('CA-18 (003) · ingresar envía el pase', async () => {
    servidor.responder('ingresar', { status: 201, cuerpo: sesion });
    await ingresar(URL_BASE, { ...ingreso, pase: OTRO_TOKEN });
    expect(servidor.pedidos[0]!.cuerpo).toStrictEqual({ ...ingreso, pase: OTRO_TOKEN });
  });

  it('CA-12 · listarProductos devuelve la lista, con el token', async () => {
    await expect(llamadas.listar_productos()).resolves.toEqual({ estado: 'listo', datos: [LECHE] });
    expect(servidor.pedidos).toHaveLength(1);
    expect(servidor.pedidos[0]).toMatchObject({
      metodo: 'GET',
      url: `${URL_BASE}/v1/productos`,
      autorizacion: `Bearer ${TOKEN}`,
      cuerpo: null,
    });
  });
});

it.each<[DeAcceso, number, string, string]>([
  ['registrar_bodega', 400, 'pedido_invalido', 'La app envió algo que el servidor no entiende. Actualiza la app.'],
  ['registrar_bodega', 409, 'celular_registrado', MENSAJE.celularRegistrado],
  ['registrar_bodega', 422, 'nombre_invalido', 'Escribe el nombre de tu bodega, con 40 letras como máximo.'],
  ['registrar_bodega', 422, 'celular_invalido', MENSAJE.celularInvalido],
  ['registrar_bodega', 422, 'pin_invalido', 'El PIN tiene 6 números.'],
  ['registrar_bodega', 422, 'pin_facil', MENSAJE.pinFacil],
  ['registrar_bodega', 503, 'no_disponible', MENSAJE.noDisponible],
  ['ingresar', 401, 'credenciales_invalidas', MENSAJE.credenciales],
  ['salir', 401, 'sesion_cerrada', MENSAJE.sesionCerrada],
  ['listar_productos', 401, 'sesion_cerrada', MENSAJE.sesionCerrada],
  ['listar_productos', 503, 'no_disponible', MENSAJE.noDisponible],
])('CA-13 y CA-14 · %s con %i %s da «rechazado» con su mensaje', async (operacion, status, codigo, mensaje) => {
  servidor.responder(operacion, error(status, codigo, mensaje));
  await expect(llamadas[operacion]()).resolves.toEqual({ estado: 'rechazado', codigo, mensaje });
});

it.each<[DeAcceso, number, string, string]>([
  ['cambiar_pin', 400, 'pedido_invalido', 'La app envió algo que el servidor no entiende. Actualiza la app.'],
  ['cambiar_pin', 401, 'sesion_cerrada', MENSAJE.sesionCerrada],
  ['cambiar_pin', 403, 'pin_actual_errado', MENSAJE.pinActualErrado],
  ['cambiar_pin', 422, 'pin_igual', MENSAJE.pinIgual],
  ['cambiar_pin', 422, 'pin_facil', MENSAJE.pinFacil],
  ['cambiar_pin', 503, 'no_disponible', MENSAJE.noDisponible],
])('CA-17 (003) · %s con %i %s da «rechazado» con su mensaje', async (operacion, status, codigo, mensaje) => {
  servidor.responder(operacion, error(status, codigo, mensaje));
  await expect(llamadas[operacion]()).resolves.toEqual({ estado: 'rechazado', codigo, mensaje });
});

it.each<[DeAcceso, string, string, number]>([
  ['ingresar', 'demasiados_intentos', MENSAJE.demasiados, 900],
  ['cambiar_pin', 'demasiados_intentos', MENSAJE.demasiados, 1],
  ['registrar_bodega', 'demasiados_intentos', MENSAJE.demasiados, 86400],
  ['ingresar', 'conexion_frenada', MENSAJE.conexionFrenada, 3600],
  ['ingresar', 'demasiados_ingresos', MENSAJE.demasiadosIngresos, 7200],
  ['registrar_bodega', 'registros_frenados', MENSAJE.registrosFrenados, 61],
])('CA-16 (003) · %s con 429 %s trae la espera', async (operacion, codigo, mensaje, segundos) => {
  servidor.responder(operacion, error(429, codigo, mensaje, segundos));
  await expect(llamadas[operacion]()).resolves.toStrictEqual({
    estado: 'rechazado',
    codigo,
    mensaje,
    esperaSegundos: segundos,
  });
});

it.each<[string, unknown]>([
  ['en texto', '900'],
  ['cero', 0],
  ['negativa', -5],
  ['con decimales', 1.5],
])('CA-16 (003) · una espera %s no se entrega', async (_, espera) => {
  servidor.responder('ingresar', {
    status: 429,
    cuerpo: { codigo: 'demasiados_intentos', mensaje: MENSAJE.demasiados, espera_segundos: espera },
  });
  const resultado = await llamadas.ingresar();
  expect(resultado).not.toMatchObject({ estado: 'listo' });
  expect((resultado as { esperaSegundos?: unknown }).esperaSegundos).toBeUndefined();
});

it.each(operaciones)('CA-14 · %s sin red da «sin_conexion» y no lanza', async (operacion) => {
  servidor.responder(operacion, 'sin_conexion');
  await expect(llamadas[operacion]()).resolves.toEqual({ estado: 'sin_conexion' });
});

it.each<[string, DeAcceso, Respuesta]>([
  ['una página web con 200', 'registrar_bodega', { status: 200, texto: '<html></html>' }],
  ['una sesión sin bodega', 'registrar_bodega', { status: 201, cuerpo: { token: TOKEN } }],
  ['una sesión sin token', 'ingresar', { status: 201, cuerpo: { bodega: BODEGA } }],
  ['un 500 sin formato', 'ingresar', { status: 500, texto: 'error' }],
  ['un error sin mensaje', 'ingresar', { status: 401, cuerpo: { codigo: 'credenciales_invalidas' } }],
  ['un 404 vacío', 'salir', { status: 404, texto: '' }],
  ['una lista que no es lista', 'listar_productos', { status: 200, cuerpo: { productos: 'no' } }],
  ['un precio que no es número', 'listar_productos', { status: 200, cuerpo: { productos: [{ ...LECHE, precio: '450' }] } }],
  ['un 401 en blanco', 'listar_productos', { status: 401, texto: '' }],
])('CA-14 · %s en %s da «sin_conexion»', async (_, operacion, respuesta) => {
  servidor.responder(operacion, respuesta);
  await expect(llamadas[operacion]()).resolves.toEqual({ estado: 'sin_conexion' });
});

it.each(operaciones)('CA-14 · %s espera 10 segundos y no más', async (operacion) => {
  jest.useFakeTimers();
  servidor.responder(operacion, 'colgado');
  let resultado: unknown = 'esperando';
  void llamadas[operacion]().then((r) => {
    resultado = r;
  });
  await jest.advanceTimersByTimeAsync(9_999);
  expect(resultado).toBe('esperando');
  await jest.advanceTimersByTimeAsync(1);
  expect(resultado).toEqual({ estado: 'sin_conexion' });
});

it.each<[string, DeAcceso, Respuesta]>([
  ['sin red', 'registrar_bodega', 'sin_conexion'],
  ['con un 422', 'registrar_bodega', error(422, 'pin_facil', MENSAJE.pinFacil)],
  ['con un 401', 'ingresar', error(401, 'credenciales_invalidas', MENSAJE.credenciales)],
  ['con basura', 'ingresar', { status: 200, texto: PIN }],
  ['sin red', 'cambiar_pin', 'sin_conexion'],
  ['con un 429', 'cambiar_pin', error(429, 'demasiados_intentos', MENSAJE.demasiados, 900)],
  ['con basura', 'cambiar_pin', { status: 200, texto: PIN }],
])('CA-14 · una falla %s en %s no deja ver el PIN', async (_, operacion, respuesta) => {
  servidor.responder(operacion, respuesta);
  const resultado = await llamadas[operacion]();
  expect(resultado).not.toMatchObject({ estado: 'listo' });
  expect(JSON.stringify(resultado)).not.toContain(PIN);
  expect(expuestoEnAlgunLado(PIN)).toEqual([]);
  expect(JSON.stringify(resultado)).not.toContain(TOKEN);
  expect(expuestoEnAlgunLado(TOKEN)).toEqual([]);
});
