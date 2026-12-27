// El cliente de la API para el resumen (spec 015, plan.md, «Contratos»: `verResumen` y
// `verResumenDueno`, que comprueban la forma: siete `dias` y tres periodos; CA-7 desde el celular).
import type { Resultado, Resumen, ResumenDueno } from '@mi-bodega/cliente';

import {
  error,
  expuestoEnAlgunLado,
  MENSAJE,
  prepararCelular,
  type Respuesta,
  TOKEN,
} from '../acceso/tests/apoyo';
import { conHoy, elMartes } from '../acceso/tests/resumen';

const URL_BASE = 'http://servidor.prueba';

type Rutas = {
  verResumen: (url: string, token: string) => Promise<Resultado<Resumen>>;
  verResumenDueno: (url: string, token: string) => Promise<Resultado<ResumenDueno>>;
};
const rutas = () => jest.requireActual<Rutas>('@mi-bodega/cliente');
const ver = () => rutas().verResumen(URL_BASE, TOKEN);
const verDueno = () => rutas().verResumenDueno(URL_BASE, TOKEN);

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  servidor = prepararCelular();
  servidor.resumen = elMartes();
});
afterEach(() => {
  expect(servidor.violaciones).toEqual([]);
  expect(expuestoEnAlgunLado(TOKEN)).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const RUTAS = [
  ['verResumen', 'ver_resumen', '/v1/resumen', ver],
  ['verResumenDueno', 'ver_resumen_dueno', '/v1/dueno/resumen', verDueno],
] as const;

describe('verResumen y verResumenDueno', () => {
  it('cada una pide su ruta con el token y entrega lo que llega', async () => {
    await expect(ver()).resolves.toEqual({ estado: 'listo', datos: elMartes().resumen });
    await expect(verDueno()).resolves.toEqual({ estado: 'listo', datos: elMartes() });
    expect(servidor.pedidos).toMatchObject([
      {
        metodo: 'GET',
        url: `${URL_BASE}/v1/resumen`,
        autorizacion: `Bearer ${TOKEN}`,
        cuerpo: null,
      },
      {
        metodo: 'GET',
        url: `${URL_BASE}/v1/dueno/resumen`,
        autorizacion: `Bearer ${TOKEN}`,
        cuerpo: null,
      },
    ]);
  });

  it('CA-14 · una ganancia vacía, en `null` o sin venir, y una negativa, valen', async () => {
    servidor.resumen = conHoy({}, null);
    await expect(verDueno()).resolves.toMatchObject({
      estado: 'listo',
      datos: { de_hoy: { ganancia: null } },
    });
    const sinEl = { ...elMartes(), de_hoy: { sin_costo: 490, gastos: 1200 } };
    servidor.responder('ver_resumen_dueno', { status: 200, cuerpo: sinEl });
    await expect(verDueno()).resolves.toEqual({ estado: 'listo', datos: sinEl });
    servidor.resumen = conHoy({}, -50);
    await expect(verDueno()).resolves.toMatchObject({ datos: { de_hoy: { ganancia: -50 } } });
  });

  it.each(RUTAS)('%s · los rechazos llegan con su código y su mensaje', async (_, operacion, __, pedir) => {
    for (const [status, codigo, mensaje] of [
      [401, 'sesion_cerrada', MENSAJE.sesionCerrada],
      [403, 'solo_dueno', MENSAJE.soloDueno],
      [503, 'no_disponible', MENSAJE.noDisponible],
    ] as const) {
      servidor.responder(operacion, error(status, codigo, mensaje));
      await expect(pedir()).resolves.toEqual({ estado: 'rechazado', codigo, mensaje });
    }
  });

  it.each(RUTAS)('%s · sin red, o con un servidor de antes, es no tener conexión', async (_, operacion, __, pedir) => {
    servidor.responder(
      operacion,
      'sin_conexion',
      { status: 404 },
      { status: 200, texto: '<html>Página del wifi</html>' },
    );
    for (let i = 0; i < 3; i += 1) {
      await expect(pedir()).resolves.toEqual({ estado: 'sin_conexion' });
    }
  });

  it.each(RUTAS)('%s · a los 10 segundos deja de esperar', async (_, operacion, __, pedir) => {
    jest.useFakeTimers();
    servidor.responder(operacion, 'colgado');
    let resultado: unknown;
    void pedir().then((r) => (resultado = r));
    await jest.advanceTimersByTimeAsync(9_900);
    expect(resultado).toBeUndefined();
    await jest.advanceTimersByTimeAsync(200);
    expect(resultado).toEqual({ estado: 'sin_conexion' });
  });
});

/** El resumen del martes, para estropearlo: todo se puede quitar o cambiar. */
type Roto = {
  hoy?: unknown;
  de_hoy?: { vendido: unknown; devuelto?: unknown; mas_vendidos: Record<string, unknown>[] };
  de_7_dias?: { mas_vendidos?: unknown };
  del_mes?: { efectivo: unknown };
  dias: { dia?: string; vendido?: number }[];
};
const con = (cambiar: (r: Roto) => void) => {
  const todo = elMartes();
  cambiar(todo.resumen);
  return todo;
};
const MALOS: [string, ResumenDueno][] = [
  ['con seis días', con((r) => r.dias.pop())],
  ['con ocho días', con((r) => r.dias.push({ dia: '2026-12-23', vendido: 0 }))],
  ['un día sin su monto', con((r) => delete r.dias[3]!.vendido)],
  ['sin «hoy»', con((r) => delete r.hoy)],
  ['sin el periodo de hoy', con((r) => delete r.de_hoy)],
  ['sin el de 7 días', con((r) => delete r.de_7_dias)],
  ['sin el del mes', con((r) => delete r.del_mes)],
  ['un monto escrito como texto', con((r) => (r.de_hoy!.vendido = '57.50'))],
  ['un monto con decimales', con((r) => (r.del_mes!.efectivo = 665.9))],
  ['sin lo devuelto', con((r) => delete r.de_hoy!.devuelto)],
  ['sin los más vendidos', con((r) => delete r.de_7_dias!.mas_vendidos)],
  ['un más vendido sin nombre', con((r) => delete r.de_hoy!.mas_vendidos[0]!.nombre)],
  ['un más vendido sin importe', con((r) => delete r.de_hoy!.mas_vendidos[0]!.importe)],
];

describe('la forma que no es la del contrato no entra', () => {
  it.each(MALOS)('%s', async (_, malo) => {
    servidor.responder('ver_resumen', { status: 200, cuerpo: malo.resumen });
    await expect(ver()).resolves.toEqual({ estado: 'sin_conexion' });
    servidor.responder('ver_resumen_dueno', { status: 200, cuerpo: malo });
    await expect(verDueno()).resolves.toEqual({ estado: 'sin_conexion' });
  });

  it.each<[string, Respuesta]>([
    ['sin resumen', { status: 200, cuerpo: { ...elMartes(), resumen: undefined } }],
    ['sin una de las tres ganancias', { status: 200, cuerpo: { ...elMartes(), del_mes: undefined } }],
    ['sin `sin_costo`', { status: 200, cuerpo: { ...elMartes(), de_hoy: { ganancia: 1425, gastos: 1200 } } }],
    ['sin `gastos`', { status: 200, cuerpo: { ...elMartes(), de_hoy: { ganancia: 1425, sin_costo: 490 } } }],
    ['una ganancia como texto', { status: 200, cuerpo: { ...elMartes(), de_hoy: { ganancia: '14.25', sin_costo: 0, gastos: 1200 } } }],
  ])('del dueño, %s', async (_, respuesta) => {
    servidor.responder('ver_resumen_dueno', respuesta);
    await expect(verDueno()).resolves.toEqual({ estado: 'sin_conexion' });
  });
});
