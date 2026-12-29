// El cliente de la API para el PIN olvidado (spec 021, contrato/openapi.json): `verAyuda` y
// `crearPinConCodigo`, para CA-17 y CA-18, y lo nuevo de `ingresar`, para CA-19.
import { crearPinConCodigo, ingresar, verAyuda } from '@mi-bodega/cliente';

import {
  BODEGA,
  DISPOSITIVO,
  error,
  expuestoEnAlgunLado,
  MENSAJE,
  OTRO_TOKEN,
  prepararCelular,
  type Respuesta,
  TOKEN,
} from './tests/apoyo';
import { TRES } from './tests/celulares';
import { CELULAR, CODIGO, CREADO, PIN_NUEVO } from './tests/pin-olvidado';

const URL_BASE = 'http://servidor.prueba';
const DATOS = { celular: CELULAR, codigo: CODIGO, nuevo: PIN_NUEVO, dispositivo: DISPOSITIVO };
const CREADA = { token: TOKEN, bodega: BODEGA, restablecido: CREADO };

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  servidor = prepararCelular();
});
afterEach(() => {
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const ayuda = () => verAyuda(URL_BASE);
const crear = () => crearPinConCodigo(URL_BASE, DATOS);

describe('CA-17 · verAyuda', () => {
  it('pide el contacto sin token y lo entrega', async () => {
    await expect(ayuda()).resolves.toMatchObject({
      estado: 'listo',
      datos: { whatsapp: '900000009' },
    });
    expect(servidor.pedidos).toHaveLength(1);
    expect(servidor.pedidos[0]).toMatchObject({
      metodo: 'GET',
      url: `${URL_BASE}/v1/ayuda`,
      autorizacion: null,
      cuerpo: null,
    });
  });

  it.each<[string, unknown]>([
    ['en `null`', { whatsapp: null }],
    ['sin el campo', {}],
  ])('sin contacto, %s, también es una respuesta', async (_, cuerpo) => {
    servidor.responder('ayuda', { status: 200, cuerpo });
    const resultado = await ayuda();
    expect(resultado.estado).toBe('listo');
    expect((resultado as { datos: { whatsapp?: unknown } }).datos.whatsapp ?? null).toBeNull();
  });

  it('un servidor anterior, que no la tiene, no la hace lanzar', async () => {
    servidor.esAnterior = true;
    const resultado = await ayuda();
    expect((resultado as { datos?: { whatsapp?: unknown } }).datos?.whatsapp ?? null).toBeNull();
  });
});

describe('CA-18 · crearPinConCodigo', () => {
  it('envía los cuatro datos sin token, y entrega la sesión y cuándo se creó el código', async () => {
    servidor.responder('crear_pin_con_codigo', { status: 201, cuerpo: CREADA });
    await expect(crear()).resolves.toEqual({ estado: 'listo', datos: CREADA });
    expect(servidor.pedidos).toHaveLength(1);
    expect(servidor.pedidos[0]).toMatchObject({
      metodo: 'POST',
      url: `${URL_BASE}/v1/pin/olvidado`,
      autorizacion: null,
    });
    expect(servidor.pedidos[0]!.cuerpo).toStrictEqual(DATOS);
  });

  it.each<[number, string, string]>([
    [400, 'pedido_invalido', 'La app envió algo que el servidor no entiende. Actualiza la app.'],
    [401, 'codigo_de_pin_errado', MENSAJE.codigoErrado],
    [422, 'celular_invalido', MENSAJE.celularInvalido],
    [422, 'pin_facil', MENSAJE.pinFacil],
    [503, 'no_disponible', MENSAJE.noDisponible],
  ])('un %i «%s» llega con su mensaje', async (status, codigo, mensaje) => {
    servidor.responder('crear_pin_con_codigo', error(status, codigo, mensaje));
    await expect(crear()).resolves.toEqual({ estado: 'rechazado', codigo, mensaje });
  });

  it('un 429 trae la espera', async () => {
    servidor.responder(
      'crear_pin_con_codigo',
      error(429, 'conexion_frenada', MENSAJE.conexionFrenada, 1800),
    );
    await expect(crear()).resolves.toEqual({
      estado: 'rechazado',
      codigo: 'conexion_frenada',
      mensaje: MENSAJE.conexionFrenada,
      esperaSegundos: 1800,
    });
  });

  it.each<[string, object]>([
    ['sin token', { token: undefined }],
    ['con un token que no es texto', { token: 7 }],
    ['sin bodega', { bodega: undefined }],
    ['con una bodega sin nombre', { bodega: { id: BODEGA.id } }],
    ['sin decir cuándo', { restablecido: undefined }],
    ['con la hora en texto', { restablecido: 'hoy' }],
    ['con la hora partida', { restablecido: 1.5 }],
  ])('un 201 %s da «sin_conexion»', async (_, cambio) => {
    servidor.responder('crear_pin_con_codigo', { status: 201, cuerpo: { ...CREADA, ...cambio } });
    await expect(crear()).resolves.toEqual({ estado: 'sin_conexion' });
  });
});

describe.each([
  ['verAyuda', 'ayuda', ayuda],
  ['crearPinConCodigo', 'crear_pin_con_codigo', crear],
] as const)('%s', (_, operacion, llamar) => {
  it.each<[string, Respuesta]>([
    ['una página web', { status: 200, texto: '<html></html>' }],
    ['una página web con 201', { status: 201, texto: '<html></html>' }],
    ['algo que no es un objeto', { status: operacion === 'ayuda' ? 200 : 201, cuerpo: 'listo' }],
    ['un 500 sin formato', { status: 500, texto: 'error' }],
    ['sin red', 'sin_conexion'],
    ['la respuesta se pierde', 'se_pierde'],
  ])('%s da «sin_conexion», y no deja ver nada', async (__, respuesta) => {
    servidor.responder(operacion, respuesta);
    await expect(llamar()).resolves.toEqual({ estado: 'sin_conexion' });
    for (const secreto of [CODIGO, PIN_NUEVO]) expect(expuestoEnAlgunLado(secreto)).toEqual([]);
  });

  it('espera 10 segundos y no más', async () => {
    jest.useFakeTimers();
    servidor.responder(operacion, 'colgado');
    let resultado: unknown = 'esperando';
    void llamar().then((r) => {
      resultado = r;
    });
    await jest.advanceTimersByTimeAsync(9_999);
    expect(resultado).toBe('esperando');
    await jest.advanceTimersByTimeAsync(1);
    expect(resultado).toEqual({ estado: 'sin_conexion' });
  });
});

describe('CA-19 · ingresar cerrando los demás', () => {
  const ingreso = { celular: CELULAR, pin: '480216', dispositivo: DISPOSITIVO };

  it('lo pide, y dice cuántos cerró', async () => {
    servidor.celulares = TRES;
    await expect(ingresar(URL_BASE, { ...ingreso, cerrar_los_demas: true })).resolves.toEqual({
      estado: 'listo',
      datos: { token: OTRO_TOKEN, bodega: BODEGA, celulares_cerrados: 2 },
    });
    expect(servidor.pedidos[0]!.cuerpo).toStrictEqual({ ...ingreso, cerrar_los_demas: true });
  });

  it('con un servidor anterior entra igual', async () => {
    servidor.esAnterior = true;
    await expect(ingresar(URL_BASE, { ...ingreso, cerrar_los_demas: true })).resolves.toEqual({
      estado: 'listo',
      datos: { token: OTRO_TOKEN, bodega: BODEGA },
    });
  });
});
