// `ventasDelDia`, `verVenta` y `anularVenta` (spec 009, plan.md, «Contratos»;
// contrato/valores.md, «Errores nuevos», «Al anular» y «La lista»): qué envían y qué entregan.
import {
  anularVenta,
  type Resultado,
  type VentaAnulada,
  type VentaDetalle,
  type VentasDelDia,
  ventasDelDia,
  verVenta,
} from '@mi-bodega/cliente';

import {
  error,
  expuestoEnAlgunLado,
  MENSAJE,
  prepararCelular,
  type Respuesta,
  TOKEN,
} from '../acceso/tests/apoyo';
import { idDeVenta } from './tests/archivos';
import { AHORA, MINUTO, unDetalle, yaVendida } from './tests/hechas';
import { CO_01_COMPLETO, efectivo, GASEOSA, LECHE, TIENDA_POR_KILO, YAPE } from './tests/ventas';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

const URL_BASE = 'http://servidor.prueba';
const ID = idDeVenta(1);

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  jest.useFakeTimers();
  jest.setSystemTime(AHORA);
  servidor = prepararCelular();
  servidor.productos = TIENDA_POR_KILO;
});
afterEach(() => {
  expect(servidor.violaciones).toEqual([]);
  expect(expuestoEnAlgunLado(TOKEN)).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const DETALLE: VentaDetalle = unDetalle({
  lineas: [
    { modo: 'peso', nombre: 'Papa amarilla', gramos: 677, precio: 350, importe: 237, al_anular: 'vuelve' },
  ],
});
const FILA = {
  id: ID,
  hora: AHORA,
  primero: 'Papa amarilla',
  lineas: 1,
  medio: 'efectivo',
  total: 230,
  anulada: false,
} as const;
const SUMA = { ventas: 1, vendido: 230, anuladas: 0, anulado: 0 };
const LISTA: VentasDelDia = {
  dia: '2026-12-22',
  hoy: '2026-12-22',
  anterior: '2026-12-20',
  siguiente: null,
  suma: SUMA,
  ventas: [FILA],
  hay_mas: false,
};
const ANULADA: VentaAnulada = { venta: { ...DETALLE, anulada: AHORA }, productos: [LECHE] };

const listar = (pagina = {}) => ventasDelDia(URL_BASE, TOKEN, pagina);
const ver = () => verVenta(URL_BASE, TOKEN, ID);
const anular = () => anularVenta(URL_BASE, TOKEN, ID, AHORA);

describe('lo que envían', () => {
  it.each([
    [{}, ''],
    [{ dia: '2026-12-20' }, '?dia=2026-12-20'],
    [{ despuesDe: ID }, `?despues_de=${ID}`],
    [{ dia: '2026-12-20', despuesDe: ID }, `?dia=2026-12-20&despues_de=${ID}`],
  ])('CA-22 · `ventasDelDia` con %j pide «%s»', async (pagina, consulta) => {
    servidor.responder('listar_ventas', { status: 200, cuerpo: LISTA });
    await expect(listar(pagina)).resolves.toEqual({ estado: 'listo', datos: LISTA });
    expect(servidor.pedidos).toMatchObject([
      {
        metodo: 'GET',
        url: `${URL_BASE}/v1/ventas${consulta}`,
        autorizacion: `Bearer ${TOKEN}`,
        cuerpo: null,
      },
    ]);
  });

  it('`verVenta` pide esa venta', async () => {
    servidor.responder('ver_venta', { status: 200, cuerpo: DETALLE });
    await expect(ver()).resolves.toEqual({ estado: 'listo', datos: DETALLE });
    expect(servidor.pedidos).toMatchObject([
      {
        metodo: 'GET',
        url: `${URL_BASE}/v1/ventas/${ID}`,
        autorizacion: `Bearer ${TOKEN}`,
        cuerpo: null,
      },
    ]);
  });

  it.each([200, 201])('CA-19 · `anularVenta` envía solo la hora, y con %i entrega', async (status) => {
    servidor.responder('anular_venta', { status, cuerpo: ANULADA });
    await expect(anular()).resolves.toMatchObject({ estado: 'listo', datos: ANULADA });
    expect(servidor.pedidos).toMatchObject([
      {
        metodo: 'PUT',
        url: `${URL_BASE}/v1/ventas/${ID}/anulacion`,
        autorizacion: `Bearer ${TOKEN}`,
        texto: `{"hora":${AHORA}}`,
      },
    ]);
  });
});

describe('contra el servidor simulado', () => {
  it('CA-16 · vender CO-01, verla, anularla y volver a verla', async () => {
    yaVendida(servidor, 1, 1700, CO_01_COMPLETO, { pago: efectivo(2000) });
    await expect(ver()).resolves.toMatchObject({ datos: { total: 1700, anulada: null } });
    await expect(anular()).resolves.toMatchObject({
      estado: 'listo',
      datos: { venta: { id: ID, anulada: AHORA } },
    });
    jest.setSystemTime(AHORA + MINUTO);
    await expect(anular()).resolves.toMatchObject({ datos: { venta: { anulada: AHORA } } });
    await expect(ver()).resolves.toMatchObject({ datos: { total: 1700, anulada: AHORA } });
    await expect(listar()).resolves.toMatchObject({
      datos: { suma: { ventas: 0, vendido: 0, anuladas: 1, anulado: 1700 } },
    });
  });

  it('CA-21 · la que anuló otro celular da «rechazado» con su mensaje', async () => {
    yaVendida(servidor, 1, 450, [[LECHE, 1]]);
    servidor.otroCelularAnula(ID);
    await expect(anular()).resolves.toStrictEqual({
      estado: 'rechazado',
      codigo: 'venta_ya_anulada',
      mensaje:
        'Esta venta ya estaba anulada. Antes de devolver el dinero, pregunta si ya se devolvió.',
    });
  });

  it.each([
    ['listar', () => listar({ despuesDe: ID })],
    ['ver', ver],
    ['anular', anular],
  ])('CA-25 · %s una que no existe da «rechazado» con su mensaje', async (_, pedir) => {
    await expect(pedir()).resolves.toStrictEqual({
      estado: 'rechazado',
      codigo: 'venta_no_existe',
      mensaje: 'Esa venta no está en tus cuentas.',
    });
  });
});

const con = (cuerpo: unknown): Respuesta => ({ status: 200, cuerpo });
const LINEA = DETALLE.lineas[0]!;

describe.each<{
  nombre: string;
  operacion: 'listar_ventas' | 'ver_venta' | 'anular_venta';
  pedir: () => Promise<Resultado<unknown>>;
  rotas: [string, Respuesta][];
  buenas: [string, unknown][];
}>([
  {
    nombre: 'ventasDelDia',
    operacion: 'listar_ventas',
    pedir: listar,
    rotas: [
      ['sin `dia`', con({ ...LISTA, dia: undefined })],
      ['sin `hoy`', con({ ...LISTA, hoy: undefined })],
      ['con `anterior` en número', con({ ...LISTA, anterior: 20 })],
      ['con `siguiente` en número', con({ ...LISTA, siguiente: 23 })],
      ['sin `suma`', con({ ...LISTA, suma: undefined })],
      ['con lo vendido en texto', con({ ...LISTA, suma: { ...SUMA, vendido: '230' } })],
      ['sin lo anulado', con({ ...LISTA, suma: { ...SUMA, anulado: undefined } })],
      ['sin `ventas`', con({ ...LISTA, ventas: undefined })],
      ['sin `hay_mas`', con({ ...LISTA, hay_mas: undefined })],
      ['con una venta sin `id`', con({ ...LISTA, ventas: [FILA, { ...FILA, id: undefined }] })],
      ['con una venta sin hora', con({ ...LISTA, ventas: [{ ...FILA, hora: null }] })],
      ['con una venta sin nombre', con({ ...LISTA, ventas: [{ ...FILA, primero: undefined }] })],
      ['con un total con decimales', con({ ...LISTA, ventas: [{ ...FILA, total: 2.3 }] })],
      ['sin decir si está anulada', con({ ...LISTA, ventas: [{ ...FILA, anulada: undefined }] })],
    ],
    buenas: [
      ['un día sin ventas', { ...LISTA, suma: { ...SUMA, ventas: 0, vendido: 0 }, ventas: [] }],
      ['sin `anterior` ni `siguiente`', { ...LISTA, anterior: undefined, siguiente: undefined }],
      ['un campo nuevo', { ...LISTA, otro: 1 }],
    ],
  },
  {
    nombre: 'verVenta',
    operacion: 'ver_venta',
    pedir: ver,
    rotas: [
      ['de otra venta', con({ ...DETALLE, id: idDeVenta(2) })],
      ['sin `id`', con({ ...DETALLE, id: undefined })],
      ['sin total', con({ ...DETALLE, total: undefined })],
      ['con el total en texto', con({ ...DETALLE, total: '230' })],
      ['sin hora', con({ ...DETALLE, hora: undefined })],
      ['sin líneas', con({ ...DETALLE, lineas: undefined })],
      ['con una línea sin importe', con({ ...DETALLE, lineas: [{ ...LINEA, importe: undefined }] })],
      ['con una línea sin nombre', con({ ...DETALLE, lineas: [{ ...LINEA, nombre: undefined }] })],
      ['con una línea que no dice qué vuelve', con({ ...DETALLE, lineas: [{ ...LINEA, al_anular: undefined }] })],
      ['sin pago', con({ ...DETALLE, pago: undefined })],
      ['con «anulada» en texto', con({ ...DETALLE, anulada: 'ayer' })],
    ],
    buenas: [
      ['una sin decir «anulada»', { ...DETALLE, anulada: undefined }],
      ['una anulada', { ...DETALLE, anulada: AHORA }],
      ['«Otro monto» por Yape', { ...DETALLE, pago: YAPE, lineas: [{ modo: 'otro', importe: 230 }] }],
    ],
  },
  {
    nombre: 'anularVenta',
    operacion: 'anular_venta',
    pedir: anular,
    rotas: [
      ['de otra venta', con({ ...ANULADA, venta: { ...ANULADA.venta, id: idDeVenta(2) } })],
      ['sin la venta', con({ productos: [LECHE] })],
      ['con la venta sin total', con({ ...ANULADA, venta: { ...ANULADA.venta, total: undefined } })],
      ['sin productos', con({ venta: ANULADA.venta })],
      ['con un producto a medias', con({ ...ANULADA, productos: [{ ...LECHE, stock: undefined }] })],
      ['un 204', { status: 204 }],
    ],
    buenas: [
      ['sin productos que devolver', { ...ANULADA, productos: [] }],
      ['con dos', { ...ANULADA, productos: [LECHE, GASEOSA] }],
    ],
  },
])('$nombre', ({ operacion, pedir, rotas, buenas }) => {
  it.each([
    ['una página web con 200', { status: 200, texto: '<html></html>' }],
    ['un 500 sin formato', { status: 500, texto: 'error' }],
    ['un código que no está en el contrato', error(418, 'soy_una_tetera', 'No')],
    ...rotas,
  ] as [string, Respuesta][])('CA-19 · %s es como no tener conexión', async (_, respuesta) => {
    servidor.responder(operacion, respuesta);
    await expect(pedir()).resolves.toEqual({ estado: 'sin_conexion' });
  });

  it.each(buenas)('acepta %s', async (_, cuerpo) => {
    servidor.responder(operacion, { status: 200, cuerpo });
    await expect(pedir()).resolves.toMatchObject({
      estado: 'listo',
      datos: JSON.parse(JSON.stringify(cuerpo)) as object,
    });
  });

  it.each<[number, string, string]>([
    [400, 'pedido_invalido', 'La app envió algo que el servidor no entiende. Actualiza la app.'],
    [401, 'sesion_cerrada', MENSAJE.sesionCerrada],
    [503, 'no_disponible', MENSAJE.noDisponible],
  ])('%i %s da «rechazado» con su mensaje', async (status, codigo, mensaje) => {
    servidor.responder(operacion, error(status, codigo, mensaje));
    await expect(pedir()).resolves.toStrictEqual({ estado: 'rechazado', codigo, mensaje });
  });

  it('espera 10 segundos y no más', async () => {
    servidor.responder(operacion, 'colgado');
    let resultado: unknown = 'esperando';
    void pedir().then((r) => {
      resultado = r;
    });
    await jest.advanceTimersByTimeAsync(9_999);
    expect(resultado).toBe('esperando');
    await jest.advanceTimersByTimeAsync(1);
    expect(resultado).toEqual({ estado: 'sin_conexion' });
  });
});
