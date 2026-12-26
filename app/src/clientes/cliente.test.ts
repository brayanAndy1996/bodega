// Las cuatro rutas de clientes y lo que cambia al vender y al ver una venta (spec 010, plan.md,
// «Contratos»; contrato/valores.md, «Errores nuevos», «Crear un cliente», «Corregirlo», «Vender
// fiado» y «Leer»): qué envían y qué entregan.
import {
  bajarClientes,
  type Cliente,
  corregirCliente,
  type CuentaCliente,
  type DatosVenta,
  guardarCliente,
  type ListaClientes,
  type MovimientoDeCuenta,
  type Resultado,
  vender,
  verCuenta,
  verVenta,
} from '@mi-bodega/cliente';

import {
  error,
  expuestoEnAlgunLado,
  MENSAJE,
  type OperacionDeClientes,
  prepararCelular,
  type Respuesta,
  TOKEN,
} from '../acceso/tests/apoyo';
import { idDeVenta } from '../ventas/tests/archivos';
import { AHORA, datosDe, unDetalle } from '../ventas/tests/hechas';
import { CINCO_LECHES, fiadoA, LECHE, TIENDA_POR_KILO, YAPE } from '../ventas/tests/ventas';
import { CARMEN, CLIENTES, idDeCliente, JULIO, LUCIA } from './tests/clientes';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

const URL_BASE = 'http://servidor.prueba';
const ID = CARMEN.id;
const DATOS = { nombre: 'Sra. Carmen', celular: '987654321' };
const DEL_DUENO = { ...DATOS, edicion: 1 };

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

const UNO: MovimientoDeCuenta = {
  id: '00000000-0000-4000-8000-000000500001',
  tipo: 'fiado',
  hora: AHORA,
  cambio: 1250,
  venta_id: idDeVenta(1),
  medio: null,
  redondeo: 0,
  anulado: null,
};
const MINIMO: MovimientoDeCuenta = {
  id: UNO.id, tipo: 'fiado', hora: AHORA, cambio: 1250, redondeo: 0,
};
const LISTA: ListaClientes = { clientes: [CARMEN, JULIO], hay_mas: false };
const CUENTA: CuentaCliente = { cliente: CARMEN, movimientos: [UNO], hay_mas: false };

const bajar = (desde?: number) => bajarClientes(URL_BASE, TOKEN, desde);
const guardar = () => guardarCliente(URL_BASE, TOKEN, ID, DATOS);
const corregir = () => corregirCliente(URL_BASE, TOKEN, ID, DEL_DUENO);
const cuenta = (despuesDe?: string) => verCuenta(URL_BASE, TOKEN, ID, despuesDe);

describe('lo que envían', () => {
  it.each<[number | undefined, string]>([
    [undefined, ''],
    [0, '?desde=0'],
    [1002, '?desde=1002'],
  ])('CA-8 · `bajarClientes` desde %s pide «%s»', async (desde, consulta) => {
    servidor.responder('listar_clientes', { status: 200, cuerpo: LISTA });
    await expect(bajar(desde)).resolves.toEqual({ estado: 'listo', datos: LISTA });
    expect(servidor.pedidos).toMatchObject([
      {
        metodo: 'GET',
        url: `${URL_BASE}/v1/clientes${consulta}`,
        autorizacion: `Bearer ${TOKEN}`,
        cuerpo: null,
      },
    ]);
  });

  it.each([200, 201])('CA-20 · `guardarCliente` envía lo suyo, y con %i entrega', async (status) => {
    servidor.responder('crear_cliente', { status, cuerpo: CARMEN });
    await expect(guardar()).resolves.toMatchObject({ estado: 'listo', datos: CARMEN });
    expect(servidor.pedidos).toMatchObject([
      { metodo: 'PUT', url: `${URL_BASE}/v1/clientes/${ID}`, autorizacion: `Bearer ${TOKEN}` },
    ]);
    expect(servidor.pedidos[0]!.cuerpo).toStrictEqual(DATOS);
  });

  it('CA-25 · `corregirCliente` va por la ruta del dueño, con su `edicion`', async () => {
    servidor.responder('corregir_cliente', { status: 200, cuerpo: CARMEN });
    await expect(corregir()).resolves.toMatchObject({ estado: 'listo', datos: CARMEN });
    expect(servidor.pedidos).toMatchObject([
      {
        metodo: 'PUT',
        url: `${URL_BASE}/v1/dueno/clientes/${ID}`,
        autorizacion: `Bearer ${TOKEN}`,
      },
    ]);
    expect(servidor.pedidos[0]!.cuerpo).toStrictEqual(DEL_DUENO);
  });

  it.each<[string | undefined, string]>([
    [undefined, ''],
    [UNO.id, `?despues_de=${UNO.id}`],
  ])('CA-24 · `verCuenta` después de %s pide «%s»', async (despuesDe, consulta) => {
    servidor.responder('ver_cuenta', { status: 200, cuerpo: CUENTA });
    await expect(cuenta(despuesDe)).resolves.toEqual({ estado: 'listo', datos: CUENTA });
    expect(servidor.pedidos).toMatchObject([
      {
        metodo: 'GET',
        url: `${URL_BASE}/v1/clientes/${ID}/cuenta${consulta}`,
        autorizacion: `Bearer ${TOKEN}`,
        cuerpo: null,
      },
    ]);
  });

  it('CA-27 · ningún nombre ni celular viaja en una dirección', async () => {
    await bajar();
    await guardar();
    await corregir();
    await cuenta();
    expect(servidor.pedidos).toHaveLength(4);
    for (const { url } of servidor.pedidos) {
      expect(decodeURIComponent(url)).not.toMatch(/Carmen|987654321/i);
    }
  });
});

describe('los 409 traen al cliente como está ahora', () => {
  const CON_OTRO_NOMBRE = { ...CARMEN, nombre: 'Sra. Carmen del 302', edicion: 2 };

  it('CA-20 · `cliente_ya_guardado`', async () => {
    servidor.clientes = [CON_OTRO_NOMBRE];
    await expect(guardar()).resolves.toStrictEqual({
      estado: 'rechazado',
      codigo: 'cliente_ya_guardado',
      mensaje: 'Este cliente ya se había guardado con otros datos. Quedaron los primeros.',
      cliente: CON_OTRO_NOMBRE,
    });
  });

  it('CA-25 · `cliente_cambiado`', async () => {
    servidor.clientes = [CON_OTRO_NOMBRE];
    await expect(corregir()).resolves.toStrictEqual({
      estado: 'rechazado',
      codigo: 'cliente_cambiado',
      mensaje:
        'Este cliente cambió mientras lo escribías. Si guardas otra vez, queda lo que escribiste.',
      cliente: CON_OTRO_NOMBRE,
    });
  });

  it.each<[string, unknown]>([
    ['sin él', undefined],
    ['a medias', { ...CARMEN, deuda: undefined }],
    ['que es un texto', 'Carmen'],
  ])('%s, el rechazo y su mensaje siguen valiendo', async (_, cliente) => {
    const mensaje = 'Este cliente ya se había guardado con otros datos. Quedaron los primeros.';
    servidor.responder('crear_cliente', {
      status: 409,
      cuerpo: { codigo: 'cliente_ya_guardado', mensaje, cliente },
    });
    await expect(guardar()).resolves.toStrictEqual({
      estado: 'rechazado',
      codigo: 'cliente_ya_guardado',
      mensaje,
    });
  });

  it('solo en un 409: otro error con un cliente dentro no lo entrega', async () => {
    servidor.responder('corregir_cliente', {
      status: 404,
      cuerpo: { codigo: 'cliente_no_existe', mensaje: MENSAJE.clienteNoExiste, cliente: CARMEN },
    });
    await expect(corregir()).resolves.toStrictEqual({
      estado: 'rechazado',
      codigo: 'cliente_no_existe',
      mensaje: 'Ese cliente no está en tu bodega.',
    });
  });
});

const con = (cuerpo: unknown): Respuesta => ({ status: 200, cuerpo });
/** Lo que no es un `Cliente`. */
const MALOS: [string, object][] = [
  ['sin `id`', { ...CARMEN, id: undefined }],
  ['sin nombre', { ...CARMEN, nombre: undefined }],
  ['sin deuda', { ...CARMEN, deuda: undefined }],
  ['con la deuda en texto', { ...CARMEN, deuda: '1250' }],
  ['con la deuda con decimales', { ...CARMEN, deuda: 12.5 }],
  ['con el celular en número', { ...CARMEN, celular: 987654321 }],
  ['con la última vez en texto', { ...CARMEN, ultima_vez: 'ayer' }],
  ['sin `version`', { ...CARMEN, version: undefined }],
  ['sin `edicion`', { ...CARMEN, edicion: undefined }],
];
const conMalos = (poner: (malo: object) => unknown): [string, Respuesta][] =>
  MALOS.map(([como, malo]) => [`con un cliente ${como}`, con(poner(malo))]);
const SIN_LO_VACIO: Partial<Cliente> = { ...CARMEN };
delete SIN_LO_VACIO.celular;
delete SIN_LO_VACIO.ultima_vez;
/** Los que sí. */
const BUENOS: [string, object][] = [
  ['sin celular ni última vez, en `null`', { ...CARMEN, celular: null, ultima_vez: null }],
  ['sin esos dos campos', SIN_LO_VACIO],
  ['con saldo a favor', { ...CARMEN, deuda: -500 }],
  ['con un campo nuevo', { ...CARMEN, otro: 1 }],
];

describe.each<{
  nombre: string;
  operacion: OperacionDeClientes;
  pedir: () => Promise<Resultado<unknown>>;
  rotas: [string, Respuesta][];
  buenas: [string, unknown][];
}>([
  {
    nombre: 'bajarClientes',
    operacion: 'listar_clientes',
    pedir: () => bajar(0),
    rotas: [
      ['sin `clientes`', con({ hay_mas: false })],
      ['sin `hay_mas`', con({ clientes: [CARMEN] })],
      ['con `hay_mas` en texto', con({ ...LISTA, hay_mas: 'no' })],
      ...conMalos((malo) => ({ ...LISTA, clientes: [JULIO, malo] })),
    ],
    buenas: [
      ['una lista vacía', { clientes: [], hay_mas: false }],
      ...BUENOS.map(([como, c]): [string, unknown] => [`uno ${como}`, { ...LISTA, clientes: [c] }]),
    ],
  },
  {
    nombre: 'guardarCliente',
    operacion: 'crear_cliente',
    pedir: guardar,
    rotas: [['de otro cliente', con(LUCIA)], ...conMalos((malo) => malo), ['un 204', { status: 204 }]],
    buenas: BUENOS,
  },
  {
    nombre: 'corregirCliente',
    operacion: 'corregir_cliente',
    pedir: corregir,
    rotas: [['de otro cliente', con(LUCIA)], ...conMalos((malo) => malo), ['un 204', { status: 204 }]],
    buenas: BUENOS,
  },
  {
    nombre: 'verCuenta',
    operacion: 'ver_cuenta',
    pedir: () => cuenta(),
    rotas: [
      ['de otro cliente', con({ ...CUENTA, cliente: LUCIA })],
      ['sin cliente', con({ ...CUENTA, cliente: undefined })],
      ['sin `movimientos`', con({ ...CUENTA, movimientos: undefined })],
      ['sin `hay_mas`', con({ ...CUENTA, hay_mas: undefined })],
      ['con un movimiento sin `id`', con({ ...CUENTA, movimientos: [UNO, { ...UNO, id: null }] })],
      ['con uno sin `tipo`', con({ ...CUENTA, movimientos: [{ ...UNO, tipo: undefined }] })],
      ['con uno sin hora', con({ ...CUENTA, movimientos: [{ ...UNO, hora: undefined }] })],
      ['con uno sin `cambio`', con({ ...CUENTA, movimientos: [{ ...UNO, cambio: undefined }] })],
      ['con un `cambio` con decimales', con({ ...CUENTA, movimientos: [{ ...UNO, cambio: 1.5 }] })],
      ['con la venta en número', con({ ...CUENTA, movimientos: [{ ...UNO, venta_id: 7 }] })],
      // 011
      ['con uno sin `redondeo`', con({ ...CUENTA, movimientos: [{ ...UNO, redondeo: undefined }] })],
      ['con un `redondeo` con decimales', con({ ...CUENTA, movimientos: [{ ...UNO, redondeo: 0.5 }] })],
      ['con «anulado» en texto', con({ ...CUENTA, movimientos: [{ ...UNO, anulado: 'ayer' }] })],
      ...conMalos((malo) => ({ ...CUENTA, cliente: malo })),
    ],
    buenas: [
      ['una cuenta sin movimientos', { ...CUENTA, movimientos: [] }],
      ['un `cambio` bajo cero', { ...CUENTA, movimientos: [{ ...UNO, cambio: -500 }] }],
      [
        'un pago con su redondeo, y otro anulado',
        {
          ...CUENTA,
          movimientos: [
            { ...UNO, tipo: 'pago', cambio: -850, venta_id: null, medio: 'efectivo', redondeo: 7 },
            { ...UNO, tipo: 'pago', cambio: -850, venta_id: null, medio: 'tarjeta', anulado: AHORA },
          ],
        },
      ],
      ['un movimiento sin los campos que pueden faltar', { ...CUENTA, movimientos: [MINIMO] }],
      ['un campo nuevo', { ...CUENTA, otro: 1 }],
      ...BUENOS.map(([como, c]): [string, unknown] => [`un cliente ${como}`, { ...CUENTA, cliente: c }]),
    ],
  },
])('$nombre', ({ operacion, pedir, rotas, buenas }) => {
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
    [403, 'solo_dueno', MENSAJE.soloDueno],
    [404, 'cliente_no_existe', 'Ese cliente no está en tu bodega.'],
    [
      422,
      'nombre_de_cliente_invalido',
      'Escribe el nombre del cliente con letras o números, 40 como máximo.',
    ],
    [422, 'celular_invalido', MENSAJE.celularInvalido],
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

describe('contra el servidor simulado', () => {
  it('CA-20 · guardar dos veces crea a uno solo; con lo vacío, sin celular', async () => {
    const nuevo = idDeCliente(77);
    const crear = () =>
      guardarCliente(URL_BASE, TOKEN, nuevo, { nombre: 'Rosa inventada', celular: null });
    const quedo = { id: nuevo, nombre: 'Rosa inventada', celular: null, deuda: 0, edicion: 1 };
    await expect(crear()).resolves.toMatchObject({ estado: 'listo', datos: quedo });
    await expect(crear()).resolves.toMatchObject({ estado: 'listo', datos: quedo });
    expect(servidor.clientes).toHaveLength(CLIENTES.length + 1);
  });

  it('CA-24 · 120 movimientos, 10 en el mismo instante, llegan en 50, 50 y 20', async () => {
    for (let i = 0; i < 120; i += 1) {
      servidor.otroCelularFia(LUCIA.id, 100 + i, AHORA - Math.max(0, i - 9) * 1000);
    }
    const vistos: MovimientoDeCuenta[] = [];
    const paginas: number[] = [];
    for (let sigue = true; sigue; ) {
      const pagina = await verCuenta(URL_BASE, TOKEN, LUCIA.id, vistos.at(-1)?.id);
      if (pagina.estado !== 'listo') throw new Error(`La cuenta dio «${pagina.estado}»`);
      vistos.push(...pagina.datos.movimientos);
      paginas.push(pagina.datos.movimientos.length);
      sigue = pagina.datos.hay_mas;
    }
    expect(paginas).toEqual([50, 50, 20]);
    expect(new Set(vistos.map((m) => m.id)).size).toBe(120);
  });
});

describe('vender fiado y ver esa venta', () => {
  const VENTA = idDeVenta(7);
  const FIADA: DatosVenta = datosDe(2250, CINCO_LECHES, AHORA, fiadoA(CARMEN));
  const enviar = (datos = FIADA) => vender(URL_BASE, TOKEN, VENTA, datos);
  const GUARDADA = { id: VENTA, total: 2250, productos: [LECHE], cliente: CARMEN };

  it('CA-2 · CO-06: la respuesta trae al cliente con su deuda de ahora', async () => {
    servidor.clientes = [{ ...CARMEN, deuda: 0 }];
    await expect(enviar()).resolves.toMatchObject({
      estado: 'listo',
      datos: { id: VENTA, total: 2250, cliente: { id: CARMEN.id, deuda: 2250 } },
    });
    expect(servidor.pedidos[0]!.cuerpo).toMatchObject({
      pago: { medio: 'fiado', cliente_id: CARMEN.id },
    });
  });

  it.each<[string, unknown]>([
    ['de otro cliente', { ...GUARDADA, cliente: LUCIA }],
    ['con el cliente a medias', { ...GUARDADA, cliente: { ...CARMEN, deuda: undefined } }],
  ])('CA-27 · una respuesta %s no dice nada de esta venta', async (_, cuerpo) => {
    servidor.responder('vender', { status: 201, cuerpo });
    await expect(enviar()).resolves.toEqual({ estado: 'inesperada' });
  });

  it('014, CA-5 · un fiado sin el cliente también entró: con la sesión cerrada no se dice', async () => {
    const cuerpo = { id: VENTA, total: 2250, productos: [] };
    servidor.responder('vender', { status: 201, cuerpo });
    await expect(enviar()).resolves.toEqual({ estado: 'listo', datos: cuerpo });
  });

  it('una venta que no es fiada sigue sin necesitar al cliente', async () => {
    servidor.responder('vender', {
      status: 201,
      cuerpo: { ...GUARDADA, cliente: undefined },
    });
    await expect(enviar({ ...FIADA, pago: YAPE })).resolves.toMatchObject({ estado: 'listo' });
  });

  it('CA-30 · `verVenta` entiende un fiado, y sin a quién no', async () => {
    const detalle = unDetalle({ pago: fiadoA(CARMEN), monto_exacto: 2250, redondeo: 0, total: 2250 });
    const ver = () => verVenta(URL_BASE, TOKEN, detalle.id);
    servidor.responder('ver_venta', con(detalle), con({ ...detalle, pago: { medio: 'fiado' } }));
    await expect(ver()).resolves.toMatchObject({ estado: 'listo', datos: detalle });
    await expect(ver()).resolves.toEqual({ estado: 'sin_conexion' });
  });
});
