// `registrarPago`, `anularPago` y lo que cambia al anular una venta fiada (spec 011, plan.md,
// «Contratos»; contrato/valores.md, «Errores nuevos», «Pagar», «Anular un pago» y «Anular una venta
// fiada»): qué envían y qué entregan.
import {
  anularVenta,
  type Cliente,
  type MovimientoDeCuenta,
  type PagoGuardado,
  type Resultado,
  type VentaAnulada,
} from '@mi-bodega/cliente';

import {
  type CualOperacion,
  error,
  expuestoEnAlgunLado,
  MENSAJE,
  prepararCelular,
  type Respuesta,
  TOKEN,
} from '../acceso/tests/apoyo';
import { idDeVenta } from '../ventas/tests/archivos';
import { AHORA, unDetalle } from '../ventas/tests/hechas';
import { fiadoA, LECHE, TIENDA_POR_KILO, YAPE } from '../ventas/tests/ventas';
import { CARMEN, CLIENTES, LUCIA } from './tests/clientes';
import { idDePago, rutasDePagos } from './tests/pagos';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

const URL_BASE = 'http://servidor.prueba';
const ID = idDePago(1);

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  jest.useFakeTimers();
  jest.setSystemTime(AHORA);
  servidor = prepararCelular();
  servidor.productos = TIENDA_POR_KILO;
  servidor.clientes = CLIENTES;
});
afterEach(() => {
  expect(servidor.violaciones).toEqual([]);
  for (const secreto of [TOKEN, 'Carmen', '987654321']) {
    expect(expuestoEnAlgunLado(secreto)).toEqual([]);
  }
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const PAGO: MovimientoDeCuenta = {
  id: ID,
  tipo: 'pago',
  hora: AHORA,
  cambio: -1000,
  venta_id: null,
  medio: 'efectivo',
  redondeo: 0,
  anulado: null,
};
const GUARDADO: PagoGuardado = { pago: PAGO, cliente: { ...CARMEN, deuda: 250 } };
const ANULADO: PagoGuardado = { pago: { ...PAGO, anulado: AHORA }, cliente: CARMEN };
const DATOS = { monto: 1000, medio: 'efectivo' as const };

const registrar = () => rutasDePagos().registrarPago(URL_BASE, TOKEN, CARMEN.id, ID, DATOS);
const anular = () => rutasDePagos().anularPago(URL_BASE, TOKEN, ID);

describe('lo que envían', () => {
  it.each([200, 201])('CA-20 · `registrarPago`: el monto y el medio, y con %i entrega', async (status) => {
    servidor.responder('registrar_pago', { status, cuerpo: GUARDADO });
    await expect(registrar()).resolves.toMatchObject({ estado: 'listo', datos: GUARDADO });
    expect(servidor.pedidos).toMatchObject([
      {
        metodo: 'PUT',
        url: `${URL_BASE}/v1/clientes/${CARMEN.id}/pagos/${ID}`,
        autorizacion: `Bearer ${TOKEN}`,
      },
    ]);
    // Ni la deuda que se veía, ni el nombre.
    expect(servidor.pedidos[0]!.cuerpo).toStrictEqual(DATOS);
  });

  it.each([200, 201])('CA-24 · `anularPago`: nada más que cuál, y con %i entrega', async (status) => {
    servidor.responder('anular_pago', { status, cuerpo: ANULADO });
    await expect(anular()).resolves.toMatchObject({ estado: 'listo', datos: ANULADO });
    expect(servidor.pedidos).toMatchObject([
      {
        metodo: 'PUT',
        url: `${URL_BASE}/v1/dueno/pagos/${ID}/anulacion`,
        autorizacion: `Bearer ${TOKEN}`,
        texto: '{}',
      },
    ]);
  });
});

describe('contra el servidor simulado', () => {
  it('pagar 10.00, repetirlo, anularlo y repetirlo', async () => {
    const pagado = { estado: 'listo', datos: { pago: { cambio: -1000, anulado: null }, cliente: { deuda: 250 } } };
    await expect(registrar()).resolves.toMatchObject(pagado);
    await expect(registrar()).resolves.toMatchObject(pagado);
    const anulado = { estado: 'listo', datos: { pago: { anulado: AHORA }, cliente: { deuda: 1250 } } };
    await expect(anular()).resolves.toMatchObject(anulado);
    await expect(anular()).resolves.toMatchObject(anulado);
  });

  it('los dos 409 traen al cliente como está ahora', async () => {
    servidor.otroCelularPaga(CARMEN.id, 1000);
    const cliente = servidor.cliente(CARMEN.id);
    await expect(registrar()).resolves.toStrictEqual({
      estado: 'rechazado',
      codigo: 'pago_mayor_que_la_deuda',
      mensaje: 'Ahora debe menos que eso. Mira cuánto debe y anota el pago otra vez.',
      cliente,
    });
    servidor.yaPago(CARMEN.id, ID, { monto: 100, medio: 'tarjeta' });
    await expect(registrar()).resolves.toStrictEqual({
      estado: 'rechazado',
      codigo: 'pago_ya_guardado',
      mensaje: 'El pago que tocaste antes sí se anotó. Revisa la cuenta antes de anotar otro.',
      cliente: servidor.cliente(CARMEN.id),
    });
  });
});

const con = (cuerpo: unknown): Respuesta => ({ status: 200, cuerpo });
const conPago = (como: PagoGuardado, cambios: object) =>
  con({ ...como, pago: { ...como.pago, ...cambios } });
const conCliente = (como: PagoGuardado, cambios: Partial<Record<keyof Cliente, unknown>>) =>
  con({ ...como, cliente: { ...como.cliente, ...cambios } });
/** Lo que no sirve de ninguna de las dos. */
const rotasDe = (como: PagoGuardado): [string, Respuesta][] => [
  ['de otro pago', conPago(como, { id: idDePago(2) })],
  ['sin el pago', con({ cliente: como.cliente })],
  ['con un pago sin `cambio`', conPago(como, { cambio: undefined })],
  ['con un `cambio` con decimales', conPago(como, { cambio: -10.5 })],
  ['con un pago sin hora', conPago(como, { hora: undefined })],
  ['con un pago sin `redondeo`', conPago(como, { redondeo: undefined })],
  ['con «anulado» en texto', conPago(como, { anulado: 'ayer' })],
  ['sin el cliente', con({ pago: como.pago })],
  ['con el cliente sin deuda', conCliente(como, { deuda: undefined })],
  ['con la deuda en texto', conCliente(como, { deuda: '250' })],
  ['un 204', { status: 204 }],
];

describe.each<{
  nombre: string;
  operacion: CualOperacion;
  pedir: () => Promise<Resultado<unknown>>;
  rotas: [string, Respuesta][];
  buenas: [string, unknown][];
  errores: [number, string, string][];
}>([
  {
    nombre: 'registrarPago',
    operacion: 'registrar_pago',
    pedir: registrar,
    rotas: [['de otro cliente', conCliente(GUARDADO, { id: LUCIA.id })], ...rotasDe(GUARDADO)],
    buenas: [
      ['uno con redondeo', { ...GUARDADO, pago: { ...PAGO, redondeo: 7 } }],
      ['uno que ya se anuló', ANULADO],
      ['uno sin los campos vacíos', { ...GUARDADO, pago: { ...PAGO, venta_id: undefined, anulado: undefined } }],
      ['un campo nuevo', { ...GUARDADO, otro: 1 }],
    ],
    errores: [
      [404, 'cliente_no_existe', 'Ese cliente no está en tu bodega.'],
      [
        422,
        'pago_invalido',
        'Escribe cuánto te pagó. En efectivo, sin céntimos sueltos: S/ 8.50, no S/ 8.57.',
      ],
    ],
  },
  {
    nombre: 'anularPago',
    operacion: 'anular_pago',
    pedir: anular,
    // Como al anular una venta: si no dice cuándo se anuló, no lo está.
    rotas: [['de un pago que sigue valiendo', con(GUARDADO)], ...rotasDe(ANULADO)],
    buenas: [
      ['uno que deja saldo a favor', { ...ANULADO, cliente: { ...CARMEN, deuda: -500 } }],
      ['un campo nuevo', { ...ANULADO, otro: 1 }],
    ],
    errores: [
      [403, 'solo_dueno', MENSAJE.soloDueno],
      [404, 'pago_no_existe', 'Ese pago no está en tu bodega.'],
    ],
  },
])('$nombre', ({ operacion, pedir, rotas, buenas, errores }) => {
  it.each([
    ['una página web con 200', { status: 200, texto: '<html></html>' }],
    ['un aviso del wifi con 200', con({ ok: true })],
    ['un 500 sin formato', { status: 500, texto: 'error' }],
    ['un código que no está en el contrato', error(418, 'soy_una_tetera', 'No')],
    ...rotas,
  ] as [string, Respuesta][])('%s es como no tener conexión', async (_, respuesta) => {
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
    ...errores,
    [503, 'no_disponible', MENSAJE.noDisponible],
  ])('%i %s da «rechazado» con su mensaje', async (status, codigo, mensaje) => {
    servidor.responder(operacion, error(status, codigo, mensaje));
    await expect(pedir()).resolves.toStrictEqual({ estado: 'rechazado', codigo, mensaje });
  });

  it('CA-21 · espera 10 segundos y no más', async () => {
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

describe('CA-24 y CA-28 · `anularVenta` con un fiado', () => {
  const venta = unDetalle({
    pago: fiadoA(CARMEN), monto_exacto: 1700, redondeo: 0, total: 1700, anulada: AHORA,
  });
  const ANULADA: VentaAnulada = { venta, productos: [LECHE], cliente: CARMEN };
  const anularla = () => anularVenta(URL_BASE, TOKEN, idDeVenta(1), AHORA);

  it('entrega a su cliente con la deuda de ahora', async () => {
    servidor.responder('anular_venta', { status: 201, cuerpo: ANULADA });
    await expect(anularla()).resolves.toMatchObject({ estado: 'listo', datos: ANULADA });
  });

  it.each<[string, unknown]>([
    ['sin su cliente', undefined],
    ['con otro cliente', LUCIA],
    ['con el cliente a medias', { ...CARMEN, deuda: undefined }],
  ])('%s es como no tener conexión', async (_, cliente) => {
    servidor.responder('anular_venta', con({ ...ANULADA, cliente }));
    await expect(anularla()).resolves.toEqual({ estado: 'sin_conexion' });
  });

  it('una que no es fiada sigue sin necesitarlo', async () => {
    const cuerpo = { venta: { ...venta, pago: YAPE }, productos: [LECHE] };
    servidor.responder('anular_venta', con(cuerpo));
    await expect(anularla()).resolves.toMatchObject({ estado: 'listo', datos: cuerpo });
  });
});
