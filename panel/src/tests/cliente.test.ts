// Las ocho llamadas de `@mi-bodega/cliente/panel`, para CA-18, CA-20 y CA-21 de la 020 y CA-17 de la 021: el
// pedido del contrato, y ninguna respuesta que no lo cumpla se da por buena.
import {
  activarBodega,
  buscarBodegas,
  crearCodigoDePin,
  deshacerActivacion,
  ingresarAlPanel,
  liberarNumero,
  salirDelPanel,
  verBodega,
  type BodegaConPagos,
} from '@mi-bodega/cliente/panel';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';

import {
  idDeBodega,
  idDePago,
  INGRESO_ANTERIOR,
  MENSAJE,
  pago,
  ROSITA,
  SOL,
  VENCE,
} from './datos';
import { error, respuesta } from './servidor';

const URL_BASE = 'http://servidor.prueba';
const TOKEN = 'ab'.repeat(32);
const ID = idDeBodega(1);
const PAGO = idDePago(1);
const INGRESO = { usuario: ' Ejemplo ', clave: 'Clave de-mentira', codigo: '480 001' };
const DATOS = { plan: 'basico', meses: 1, monto: 3000, ultimo_dia: '2027-02-06' } as const;

const sesion = { token: TOKEN, usuario: 'ejemplo', anterior: INGRESO_ANTERIOR };
const lista = { hoy: '2026-12-28', bodegas: [ROSITA, SOL], siguiente: `50.${ID}` };
const conPagos: BodegaConPagos = {
  bodega: { ...ROSITA, plan: 'basico', estado: 'activa', ultimo_dia: '2027-02-06' },
  si_activas: ['2027-03-06', '2027-04-06'],
  activaciones: [pago(1), pago(2, { deshecha: true, monto: 0, meses: 12 })],
  deshacer: {
    activacion_id: PAGO,
    plan: 'negocio',
    estado: 'prueba',
    ultimo_dia: '2027-01-06',
  },
};

type Llamada = {
  pedir: () => Promise<unknown>;
  pedido: { metodo: string; ruta: string; token: boolean; cuerpo: unknown };
  exito: number;
  bueno: object | undefined;
};

const LLAMADAS: Record<string, Llamada> = {
  ingresarAlPanel: {
    pedir: () => ingresarAlPanel(URL_BASE, INGRESO),
    pedido: { metodo: 'POST', ruta: '/v1/panel/sesiones', token: false, cuerpo: INGRESO },
    exito: 201,
    bueno: sesion,
  },
  salirDelPanel: {
    pedir: () => salirDelPanel(URL_BASE, TOKEN),
    pedido: { metodo: 'DELETE', ruta: '/v1/panel/sesiones/actual', token: true, cuerpo: null },
    exito: 204,
    bueno: undefined,
  },
  buscarBodegas: {
    pedir: () => buscarBodegas(URL_BASE, TOKEN, { filtro: 'todas', texto: '100%_ñ' }),
    pedido: {
      metodo: 'POST',
      ruta: '/v1/panel/bodegas/buscar',
      token: true,
      cuerpo: { filtro: 'todas', texto: '100%_ñ' },
    },
    exito: 200,
    bueno: lista,
  },
  verBodega: {
    pedir: () => verBodega(URL_BASE, TOKEN, ID),
    pedido: { metodo: 'GET', ruta: `/v1/panel/bodegas/${ID}`, token: true, cuerpo: null },
    exito: 200,
    bueno: conPagos,
  },
  activarBodega: {
    pedir: () => activarBodega(URL_BASE, TOKEN, ID, PAGO, DATOS),
    pedido: {
      metodo: 'PUT',
      ruta: `/v1/panel/bodegas/${ID}/activaciones/${PAGO}`,
      token: true,
      cuerpo: DATOS,
    },
    exito: 200,
    bueno: conPagos,
  },
  deshacerActivacion: {
    pedir: () => deshacerActivacion(URL_BASE, TOKEN, ID, PAGO),
    pedido: {
      metodo: 'DELETE',
      ruta: `/v1/panel/bodegas/${ID}/activaciones/${PAGO}`,
      token: true,
      cuerpo: null,
    },
    exito: 200,
    bueno: conPagos,
  },
  crearCodigoDePin: {
    pedir: () => crearCodigoDePin(URL_BASE, TOKEN, ID),
    pedido: {
      metodo: 'POST',
      ruta: `/v1/panel/bodegas/${ID}/codigos-de-pin`,
      token: true,
      cuerpo: null,
    },
    exito: 201,
    bueno: { codigo: '001234567890', vence: VENCE },
  },
  liberarNumero: {
    pedir: () => liberarNumero(URL_BASE, TOKEN, ID),
    pedido: {
      metodo: 'PUT',
      ruta: `/v1/panel/bodegas/${ID}/liberacion`,
      token: true,
      cuerpo: null,
    },
    exito: 200,
    bueno: { ...conPagos, bodega: { ...ROSITA, celular: null }, activaciones: [], deshacer: null },
  },
};
const TODAS = Object.entries(LLAMADAS);
const CON_CUERPO = TODAS.filter(([, { bueno }]) => bueno);
const SIN_CONEXION = { estado: 'sin_conexion' };

let responder: (signal: AbortSignal) => Response | Promise<Response>;
let pedidos: { metodo: string; url: string; autorizacion: string | null; cuerpo: unknown }[];

beforeEach(() => {
  pedidos = [];
  vi.stubGlobal('fetch', async (entrada: RequestInfo | URL, opciones?: RequestInit) => {
    const pedido = new Request(entrada, opciones);
    const texto = await pedido.text();
    pedidos.push({
      metodo: pedido.method,
      url: pedido.url,
      autorizacion: pedido.headers.get('authorization'),
      cuerpo: texto ? (JSON.parse(texto) as unknown) : null,
    });
    return responder(pedido.signal);
  });
});
afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
});

const contesta = (status: number, cuerpo?: unknown) => {
  responder = () => respuesta({ status, cuerpo });
};

describe('el pedido del contrato', () => {
  it.each(TODAS)('%s', async (_, { pedir, pedido, exito, bueno }) => {
    contesta(exito, bueno);
    await expect(pedir()).resolves.toEqual({ estado: 'listo', datos: bueno ?? null });
    expect(pedidos).toStrictEqual([
      {
        metodo: pedido.metodo,
        url: `${URL_BASE}${pedido.ruta}`,
        autorizacion: pedido.token ? `Bearer ${TOKEN}` : null,
        cuerpo: pedido.cuerpo,
      },
    ]);
  });

  it('CA-18 · la página que sigue se pide tal como llegó', async () => {
    contesta(200, lista);
    await buscarBodegas(URL_BASE, TOKEN, { filtro: 'solo_ver', siguiente: lista.siguiente });
    expect(pedidos[0]!.cuerpo).toStrictEqual({ filtro: 'solo_ver', siguiente: `50.${ID}` });
  });
});

describe('lo que puede venir vacío', () => {
  const sinCelular = { ...ROSITA };
  delete sinCelular.celular;
  const sinDeshacer = { ...conPagos };
  delete sinDeshacer.deshacer;
  it.each([
    ['ingresarAlPanel', { ...sesion, anterior: null }],
    ['ingresarAlPanel', { token: TOKEN, usuario: 'ejemplo' }],
    ['buscarBodegas', { hoy: '2026-12-28', bodegas: [], siguiente: null }],
    ['buscarBodegas', { hoy: '2026-12-28', bodegas: [] }],
    ['buscarBodegas', { ...lista, bodegas: [sinCelular, { ...ROSITA, celular: null }] }],
    ['verBodega', { ...conPagos, activaciones: [], deshacer: null }],
    ['verBodega', { ...sinDeshacer, si_activas: [] }],
    ['deshacerActivacion', { ...conPagos, deshacer: null }],
  ])('%s acepta %j', async (cual, cuerpo) => {
    const { pedir, exito } = LLAMADAS[cual]!;
    contesta(exito, cuerpo);
    await expect(pedir()).resolves.toMatchObject({ estado: 'listo', datos: cuerpo });
  });
});

describe('un cuerpo que no cumple el contrato no se da por bueno', () => {
  it.each(CON_CUERPO)('%s, con otra cosa', async (_, { pedir, exito }) => {
    for (const cuerpo of [null, [], {}, 'listo', 7, true, { datos: {} }]) {
      contesta(exito, cuerpo);
      await expect(pedir(), JSON.stringify(cuerpo)).resolves.toEqual(SIN_CONEXION);
    }
  });

  it.each(['token', 'usuario'])('CA-18 · una sesión con «%s» malo', async (campo) => {
    // `undefined` no se escribe en el cuerpo: es que falta.
    for (const valor of [undefined, null, 7]) {
      contesta(201, { ...sesion, [campo]: valor });
      await expect(LLAMADAS.ingresarAlPanel!.pedir()).resolves.toEqual(SIN_CONEXION);
    }
  });

  it('CA-18 · un ingreso anterior que no es un instante', async () => {
    for (const anterior of ['ayer', 1.5, {}]) {
      contesta(201, { ...sesion, anterior });
      await expect(LLAMADAS.ingresarAlPanel!.pedir()).resolves.toEqual(SIN_CONEXION);
    }
  });

  const BODEGA_MALA: [string, unknown][] = [
    ...['id', 'nombre', 'plan', 'estado', 'ultimo_dia', 'registrada'].flatMap(
      (campo): [string, unknown][] => [
        [campo, undefined],
        [campo, null],
        [campo, 7],
      ],
    ),
    ['celular', 900000001],
    ['plan', 'oro'],
    ['estado', 'vencida'],
    ['ultimo_dia', '06/01/2027'],
    ['ultimo_dia', '2027-1-6'],
    ['registrada', '2026-12-22T05:00:00Z'],
  ];

  it.each(BODEGA_MALA)('CA-18 · una bodega con «%s»: %j', async (campo, valor) => {
    const mala = { ...ROSITA, [campo]: valor };
    contesta(200, { ...lista, bodegas: [SOL, mala] });
    await expect(LLAMADAS.buscarBodegas!.pedir()).resolves.toEqual(SIN_CONEXION);
    contesta(200, { ...conPagos, bodega: mala });
    for (const cual of ['verBodega', 'activarBodega', 'deshacerActivacion']) {
      await expect(LLAMADAS[cual]!.pedir(), cual).resolves.toEqual(SIN_CONEXION);
    }
  });

  it.each<[string, unknown]>([
    ['hoy', undefined],
    ['hoy', '28/12/2026'],
    ['bodegas', undefined],
    ['bodegas', {}],
    ['bodegas', [null]],
    ['siguiente', 50],
  ])('CA-18 · una lista con «%s»: %j', async (campo, valor) => {
    contesta(200, { ...lista, [campo]: valor });
    await expect(LLAMADAS.buscarBodegas!.pedir()).resolves.toEqual(SIN_CONEXION);
  });

  const PAGO_MALO: [string, unknown][] = [
    ...['id', 'dia', 'administrador', 'plan', 'meses', 'monto', 'ultimo_dia', 'deshecha'].map(
      (campo): [string, unknown] => [campo, undefined],
    ),
    ['dia', '28/12/2026'],
    ['administrador', null],
    ['plan', 'oro'],
    ['meses', '1'],
    ['meses', 1.5],
    ['monto', 30.5],
    ['monto', '3000'],
    ['monto', -1],
    ['ultimo_dia', 'nunca'],
    ['deshecha', 0],
  ];
  const CON_PAGOS_MALOS: [string, object][] = [
    ...PAGO_MALO.map(([campo, valor]): [string, object] => [
      `un pago con «${campo}»: ${JSON.stringify(valor)}`,
      { activaciones: [pago(1), { ...pago(2), [campo]: valor }] },
    ]),
    ['sin pagos', { activaciones: undefined }],
    ['pagos que no son una lista', { activaciones: {} }],
    ['sin las fechas', { si_activas: undefined }],
    ['fechas que no son una lista', { si_activas: '2027-02-06' }],
    ['una fecha mal escrita', { si_activas: ['2027-02-06', '6/3/2027'] }],
    ['una fecha que falta', { si_activas: [null] }],
    ...Object.entries({
      activacion_id: undefined,
      plan: 'oro',
      estado: 'vencida',
      ultimo_dia: '06/01/2027',
    }).map(([campo, valor]): [string, object] => [
      `«deshacer» con «${campo}» malo`,
      { deshacer: { ...conPagos.deshacer, [campo]: valor } },
    ]),
    ['otra bodega', { bodega: SOL }],
  ];

  it.each(CON_PAGOS_MALOS)('CA-21 · %s', async (_, cambio) => {
    contesta(200, { ...conPagos, ...cambio });
    for (const cual of ['verBodega', 'activarBodega', 'deshacerActivacion']) {
      await expect(LLAMADAS[cual]!.pedir(), cual).resolves.toEqual(SIN_CONEXION);
    }
  });

  it.each<[string, unknown]>([
    ['codigo', undefined],
    ['codigo', 123456789012],
    ['codigo', '12345678901'],
    ['codigo', '1234 5678 9012'],
    ['codigo', '1234567890123'],
    ['codigo', '12345678901a'],
    ['vence', undefined],
    ['vence', '29/12/2026, 10:40'],
    ['vence', 1.5],
  ])('CA-17 (021) · un código de PIN con «%s»: %j', async (campo, valor) => {
    contesta(201, { codigo: '123456789012', vence: VENCE, [campo]: valor });
    await expect(LLAMADAS.crearCodigoDePin!.pedir()).resolves.toEqual(SIN_CONEXION);
  });

  it.each([...CON_PAGOS_MALOS, ...BODEGA_MALA.map(([campo, valor]): [string, object] => [
    `una bodega con «${campo}»: ${JSON.stringify(valor)}`,
    { bodega: { ...ROSITA, [campo]: valor } },
  ])])('CA-17 (021) · al liberar, %s', async (_, cambio) => {
    contesta(200, { ...conPagos, ...cambio });
    await expect(LLAMADAS.liberarNumero!.pedir()).resolves.toEqual(SIN_CONEXION);
  });

  it.each(CON_CUERPO)('%s, con otro 2xx', async (_, { pedir, exito, bueno }) => {
    contesta(exito === 200 ? 201 : 200, bueno);
    await expect(pedir()).resolves.toEqual(SIN_CONEXION);
  });

  it('salirDelPanel, con un 200', async () => {
    contesta(200, {});
    await expect(LLAMADAS.salirDelPanel!.pedir()).resolves.toEqual(SIN_CONEXION);
  });
});

describe.each(TODAS)('%s', (_, { pedir, exito, bueno }) => {
  it.each([
    [400, 'pedido_invalido'],
    [401, 'credenciales_invalidas'],
    [401, 'sesion_cerrada'],
    [404, 'bodega_no_existe'],
    [404, 'activacion_no_existe'],
    [409, 'bodega_cambiada'],
    [409, 'activacion_ya_guardada'],
    [422, 'meses_invalidos'],
    [422, 'monto_invalido'],
    [503, 'no_disponible'],
  ] as const)('un %i «%s» llega con su mensaje', async (status, codigo) => {
    responder = () => respuesta(error(status, codigo));
    await expect(pedir()).resolves.toEqual({
      estado: 'rechazado',
      codigo,
      mensaje: MENSAJE[codigo],
    });
  });

  it.each(['conexion_frenada', 'demasiados_intentos'] as const)(
    'un 429 «%s» trae cuánto falta, si es un número',
    async (codigo) => {
      const rechazo = { estado: 'rechazado', codigo, mensaje: MENSAJE[codigo] };
      responder = () => respuesta(error(429, codigo, { espera_segundos: 900 }));
      await expect(pedir()).resolves.toEqual({ ...rechazo, esperaSegundos: 900 });
      for (const espera_segundos of ['900', 0, -1, 1.5, null]) {
        responder = () => respuesta(error(429, codigo, { espera_segundos }));
        await expect(pedir()).resolves.toEqual(rechazo);
      }
    },
  );

  it('un error que no cumple el contrato es como no tener conexión', async () => {
    for (const cuerpo of [
      null,
      {},
      { codigo: 'bodega_cambiada' },
      { codigo: 'bodega_cambiada', mensaje: 7 },
      { codigo: 'constructor', mensaje: 'No' },
      { codigo: 'otra_cosa', mensaje: 'No' },
      { mensaje: 'No' },
    ]) {
      contesta(409, cuerpo);
      await expect(pedir(), JSON.stringify(cuerpo)).resolves.toEqual(SIN_CONEXION);
    }
  });

  it('una página web en vez de datos, con éxito o con error', async () => {
    for (const status of [200, exito === 204 ? 200 : exito, 404, 502]) {
      responder = () =>
        new Response('<!doctype html><p>Portal del wifi</p>', {
          status,
          headers: { 'content-type': 'text/html' },
        });
      await expect(pedir(), String(status)).resolves.toEqual(SIN_CONEXION);
    }
  });

  it('una respuesta cortada a la mitad', async () => {
    const status = exito === 204 ? 409 : exito;
    const entero = JSON.stringify(bueno ?? error(409, 'bodega_cambiada').cuerpo);
    const mitad = entero.slice(0, entero.length / 2);
    responder = () =>
      new Response(mitad, { status, headers: { 'content-type': 'application/json' } });
    await expect(pedir()).resolves.toEqual(SIN_CONEXION);

    responder = () =>
      new Response(
        new ReadableStream({
          start(cable) {
            cable.enqueue(new TextEncoder().encode(mitad));
            cable.error(new TypeError('terminated'));
          },
        }),
        { status, headers: { 'content-type': 'application/json' } },
      );
    await expect(pedir()).resolves.toEqual(SIN_CONEXION);
  });

  it('sin red', async () => {
    responder = () => Promise.reject(new TypeError('Failed to fetch'));
    await expect(pedir()).resolves.toEqual(SIN_CONEXION);
  });

  it.each(['no contesta', 'deja la respuesta a medias'])(
    'si %s, se corta a los 10 segundos',
    async (como) => {
      vi.useFakeTimers({ toFake: ['setTimeout', 'clearTimeout'] });
      responder = (signal) => {
        const cortada = () => new DOMException('Cortado', 'AbortError');
        if (como === 'no contesta') {
          return new Promise((_, romper) =>
            signal.addEventListener('abort', () => romper(cortada())),
          );
        }
        return new Response(
          new ReadableStream({
            start(cable) {
              cable.enqueue(new TextEncoder().encode('{"'));
              signal.addEventListener('abort', () => cable.error(cortada()));
            },
          }),
          { status: exito === 204 ? 409 : exito, headers: { 'content-type': 'application/json' } },
        );
      };
      let termino: unknown;
      void pedir().then((resultado) => (termino = resultado));
      await vi.advanceTimersByTimeAsync(9_900);
      expect(termino).toBeUndefined();
      await vi.advanceTimersByTimeAsync(200);
      vi.useRealTimers();
      await vi.waitFor(() => expect(termino).toEqual(SIN_CONEXION));
    },
  );
});

describe('CA-17 (021) · los errores nuevos llegan con su mensaje', () => {
  it.each([
    ['activarBodega', 409, 'bodega_sin_dueno'],
    ['crearCodigoDePin', 409, 'bodega_sin_dueno'],
    ['liberarNumero', 409, 'bodega_activada'],
  ] as const)('%s, un %i «%s»', async (cual, status, codigo) => {
    responder = () => respuesta(error(status, codigo));
    await expect(LLAMADAS[cual]!.pedir()).resolves.toEqual({
      estado: 'rechazado',
      codigo,
      mensaje: MENSAJE[codigo],
    });
  });

  it('el tope de códigos trae cuánto falta', async () => {
    responder = () => respuesta(error(429, 'demasiados_codigos', { espera_segundos: 7200 }));
    await expect(LLAMADAS.crearCodigoDePin!.pedir()).resolves.toEqual({
      estado: 'rechazado',
      codigo: 'demasiados_codigos',
      mensaje: MENSAJE.demasiados_codigos,
      esperaSegundos: 7200,
    });
  });
});
