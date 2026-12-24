// El cliente de la API para los celulares (spec 013, plan.md, «Contratos»): las dos funciones nuevas,
// y el 409 del tope al ingresar (CA-7, CA-19, CA-21 y CA-22 desde el celular).
import { ingresar, registrarBodega } from '@mi-bodega/cliente';

import {
  BODEGA,
  DISPOSITIVO,
  error,
  expuestoEnAlgunLado,
  MENSAJE,
  prepararCelular,
  type Respuesta,
  TOKEN,
} from './tests/apoyo';
import {
  CINCO_AJENOS,
  ESTE,
  LLENA,
  MOTO,
  OPPO,
  REDMI,
  rutasDeCelulares,
  SIN_NOMBRE,
  SOLO_DEL_SERVIDOR,
  TRES,
} from './tests/celulares';

const URL_BASE = 'http://servidor.prueba';
const PIN = '480216';
const ingreso = { celular: '900480317', pin: PIN, dispositivo: DISPOSITIVO };

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  servidor = prepararCelular();
  servidor.celulares = TRES;
});
afterEach(() => {
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const ver = () => rutasDeCelulares().verCelulares(URL_BASE, TOKEN);
const cerrar = (id = REDMI.id) => rutasDeCelulares().cerrarCelular(URL_BASE, TOKEN, id);
const FUNCIONES = [
  ['verCelulares', 'ver_celulares', ver],
  ['cerrarCelular', 'cerrar_celular', cerrar],
] as const;

describe('ver y cerrar', () => {
  it('verCelulares pide la lista con el token y la entrega en su orden', async () => {
    servidor.celulares = [SIN_NOMBRE, MOTO, REDMI, ESTE, OPPO];
    await expect(ver()).resolves.toEqual({ estado: 'listo', datos: { celulares: LLENA, tope: 5 } });
    expect(servidor.pedidos).toHaveLength(1);
    expect(servidor.pedidos[0]).toMatchObject({
      metodo: 'GET',
      url: `${URL_BASE}/v1/dueno/celulares`,
      autorizacion: `Bearer ${TOKEN}`,
      cuerpo: null,
    });
  });

  it('cerrarCelular cierra ese, con el token, y entrega los que quedan', async () => {
    await expect(cerrar()).resolves.toMatchObject({
      estado: 'listo',
      datos: { celulares: [ESTE, MOTO], tope: 5 },
    });
    expect(servidor.pedidos).toHaveLength(1);
    expect(servidor.pedidos[0]).toMatchObject({
      metodo: 'DELETE',
      url: `${URL_BASE}/v1/dueno/celulares/${REDMI.id}`,
      autorizacion: `Bearer ${TOKEN}`,
      cuerpo: null,
    });
    expect(servidor.celulares).toEqual([ESTE, MOTO]);
  });

  it('repetir el cierre también sale bien', async () => {
    await cerrar();
    await expect(cerrar()).resolves.toMatchObject({
      estado: 'listo',
      datos: { celulares: [ESTE, MOTO], tope: 5 },
    });
  });

  it('un modelo que falta o viene en `null` sirve igual', async () => {
    const sinModelo: Partial<typeof ESTE> = { ...ESTE };
    delete sinModelo.modelo;
    const cuerpo = { celulares: [sinModelo, SIN_NOMBRE], tope: 5 };
    servidor.responder('ver_celulares', { status: 200, cuerpo });
    await expect(ver()).resolves.toEqual({ estado: 'listo', datos: cuerpo });
  });

  it.each(FUNCIONES)('%s: cada rechazo trae su mensaje', async (_, operacion, llamar) => {
    const rechazos: [number, string, string][] = [
      [401, 'sesion_cerrada', SOLO_DEL_SERVIDOR],
      [403, 'solo_dueno', MENSAJE.soloDueno],
      [404, 'celular_no_existe', MENSAJE.celularNoExiste],
      [503, 'no_disponible', MENSAJE.noDisponible],
    ];
    for (const [status, codigo, mensaje] of rechazos) {
      servidor.responder(operacion, error(status, codigo, mensaje));
      await expect(llamar()).resolves.toEqual({ estado: 'rechazado', codigo, mensaje });
    }
  });

  const RARAS: [string, Respuesta][] = [
    ['una página web', { status: 200, texto: '<html></html>' }],
    ['sin lista', { status: 200, cuerpo: { tope: 5 } }],
    ['una lista que no es lista', { status: 200, cuerpo: { celulares: 'no', tope: 5 } }],
    ['sin tope', { status: 200, cuerpo: { celulares: TRES } }],
    ['un tope en texto', { status: 200, cuerpo: { celulares: TRES, tope: '5' } }],
    ['un celular sin `id`', { status: 200, cuerpo: { celulares: [{ ...ESTE, id: 7 }], tope: 5 } }],
    ['una hora en texto', { status: 200, cuerpo: { celulares: [{ ...ESTE, usado: 'ayer' }], tope: 5 } }],
    ['sin decir cuándo entró', { status: 200, cuerpo: { celulares: [{ ...ESTE, entro: null }], tope: 5 } }],
    ['`este` en texto', { status: 200, cuerpo: { celulares: [{ ...ESTE, este: 'si' }], tope: 5 } }],
    ['un modelo que no es texto', { status: 200, cuerpo: { celulares: [{ ...ESTE, modelo: {} }], tope: 5 } }],
    ['un 500 sin formato', { status: 500, texto: 'error' }],
  ];
  describe.each(FUNCIONES)('%s', (_, operacion, llamar) => {
    it.each(RARAS)('%s da «sin_conexion»', async (__, respuesta) => {
      servidor.responder(operacion, respuesta);
      await expect(llamar()).resolves.toEqual({ estado: 'sin_conexion' });
    });

    it('sin red no lanza, y no deja ver el token', async () => {
      servidor.responder(operacion, 'sin_conexion');
      await expect(llamar()).resolves.toEqual({ estado: 'sin_conexion' });
      expect(expuestoEnAlgunLado(TOKEN)).toEqual([]);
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
});

describe('CA-21 · el tope al ingresar', () => {
  beforeEach(() => {
    servidor.celulares = CINCO_AJENOS;
  });
  const TOPE = {
    estado: 'rechazado',
    codigo: 'tope_de_celulares',
    mensaje: MENSAJE.topeDeCelulares,
  };

  it('el rechazo trae los celulares que ocupan los lugares', async () => {
    await expect(ingresar(URL_BASE, ingreso)).resolves.toEqual({ ...TOPE, celulares: CINCO_AJENOS });
  });

  it('CA-22 · a quien no es el dueño, vacíos', async () => {
    servidor.entraUnVendedor = true;
    await expect(ingresar(URL_BASE, ingreso)).resolves.toEqual({ ...TOPE, celulares: [] });
  });

  it.each<[string, unknown]>([
    ['no es una lista', 'cinco'],
    ['trae algo que no es un celular', [REDMI, { modelo: 'Redmi 23053RN02A' }]],
    ['trae un nulo', [null]],
  ])('mal formada, porque %s: vacía', async (_, celulares) => {
    const { codigo, mensaje } = TOPE;
    servidor.responder('ingresar', { status: 409, cuerpo: { codigo, mensaje, celulares } });
    await expect(ingresar(URL_BASE, ingreso)).resolves.toEqual({ ...TOPE, celulares: [] });
  });

  it('con otro código no se entrega ninguna lista', async () => {
    servidor.responder('ingresar', {
      status: 401,
      cuerpo: {
        codigo: 'credenciales_invalidas',
        mensaje: MENSAJE.credenciales,
        celulares: CINCO_AJENOS,
      },
    });
    await expect(ingresar(URL_BASE, ingreso)).resolves.toEqual({
      estado: 'rechazado',
      codigo: 'credenciales_invalidas',
      mensaje: MENSAJE.credenciales,
    });
  });

  it('con `cerrar` entra: ese sale y quedan cinco', async () => {
    await expect(
      ingresar(URL_BASE, { ...ingreso, modelo: 'Infinix', cerrar: OPPO.id }),
    ).resolves.toMatchObject({ estado: 'listo', datos: { bodega: BODEGA } });
    expect(servidor.pedidos[0]!.cuerpo).toStrictEqual({
      ...ingreso,
      modelo: 'Infinix',
      cerrar: OPPO.id,
    });
    expect(servidor.celulares).toHaveLength(5);
    expect(servidor.celulares.map((c) => c.id)).not.toContain(OPPO.id);
  });

  it('el 409 no deja ver el PIN', async () => {
    const resultado = await ingresar(URL_BASE, ingreso);
    expect(JSON.stringify(resultado)).not.toContain(PIN);
    expect(expuestoEnAlgunLado(PIN)).toEqual([]);
  });

  it('al repetir un registro es un rechazo sin lista', async () => {
    servidor.responder(
      'registrar_bodega',
      error(409, 'tope_de_celulares', MENSAJE.topeDeCelulares),
    );
    const resultado = await registrarBodega(URL_BASE, BODEGA.id, {
      ...ingreso,
      nombre: BODEGA.nombre,
    });
    expect(resultado).toMatchObject(TOPE);
    expect((resultado as { celulares?: unknown[] }).celulares ?? []).toEqual([]);
  });
});
