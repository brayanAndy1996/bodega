// El cliente de la API para las ventas marcadas (spec 014, plan.md, «Contratos»), y lo que cambia al
// vender: el código que la app no conoce y el fiado sin `cliente` (CA-20 y CA-5 desde el celular).
import { type DatosVenta, vender, verVenta } from '@mi-bodega/cliente';

import {
  error,
  expuestoEnAlgunLado,
  MENSAJE,
  prepararCelular,
  type Respuesta,
  TOKEN,
} from '../acceso/tests/apoyo';
import { EL_23, SOLO_DEL_SERVIDOR } from '../acceso/tests/celulares';
import { CARMEN, CLIENTES, LUCIA } from '../clientes/tests/clientes';
import { datosDe } from './tests/hechas';
import {
  comoLlega,
  DESCONOCIDO,
  HORA_CORREGIDA,
  LAS_DEL_DIBUJO,
  lasDelDibujo,
  LLEGO_TRAS_CONTAR,
  muchasMarcadas,
  PRECIO_DISTINTO,
  rutasDeMarcadas,
  TOTAL_DISTINTO,
  TRAS_UN_CIERRE,
  unaMarcada,
} from './tests/marcadas';
import { idDeVenta } from './tests/archivos';
import { fiadoA, irA, LECHE, TIENDA, YAPE } from './tests/ventas';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

const URL_BASE = 'http://servidor.prueba';
const RUTA = `${URL_BASE}/v1/dueno/ventas-marcadas`;
const ID = idDeVenta(7);

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  jest.useFakeTimers();
  irA(EL_23);
  servidor = prepararCelular();
  servidor.productos = TIENDA;
  servidor.clientes = CLIENTES;
});
afterEach(() => {
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const ver = (despuesDe?: string) => rutasDeMarcadas().ventasMarcadas(URL_BASE, TOKEN, despuesDe);
const revisar = (hasta = 4) => rutasDeMarcadas().revisarMarcadas(URL_BASE, TOKEN, hasta);
const FUNCIONES = [
  ['ventasMarcadas', 'ver_ventas_marcadas', () => ver()],
  ['revisarMarcadas', 'revisar_ventas_marcadas', () => revisar()],
] as const;

describe('ver y revisar', () => {
  it('ventasMarcadas pide la primera página con el token y la entrega en su orden', async () => {
    lasDelDibujo(servidor);
    const [revisada, tercera, segunda, primera] = LAS_DEL_DIBUJO;
    await expect(ver()).resolves.toEqual({
      estado: 'listo',
      datos: {
        ventas: [
          comoLlega(primera!),
          comoLlega(segunda!),
          comoLlega(tercera!),
          comoLlega(revisada!, false),
        ],
        nuevas: 3,
        hasta: 4,
        hay_mas: false,
      },
    });
    expect(servidor.pedidos).toHaveLength(1);
    expect(servidor.pedidos[0]).toMatchObject({
      metodo: 'GET',
      url: RUTA,
      autorizacion: `Bearer ${TOKEN}`,
      cuerpo: null,
    });
  });

  it('CA-22 · con `despuesDe`, las que siguen a esa', async () => {
    servidor.marcadas = muchasMarcadas(45);
    await expect(ver(idDeVenta(26))).resolves.toMatchObject({
      estado: 'listo',
      datos: { nuevas: 45, hasta: 45, hay_mas: true },
    });
    expect(servidor.pedidos[0]!.url).toBe(`${RUTA}?despues_de=${idDeVenta(26)}`);
  });

  it('CA-23 · revisarMarcadas envía hasta dónde vio, y entrega cuántas faltan', async () => {
    servidor.marcadas = LAS_DEL_DIBUJO;
    await expect(revisar(3)).resolves.toEqual({ estado: 'listo', datos: { nuevas: 1 } });
    expect(servidor.pedidos).toHaveLength(1);
    expect(servidor.pedidos[0]).toMatchObject({
      metodo: 'PUT',
      url: `${RUTA}/revision`,
      autorizacion: `Bearer ${TOKEN}`,
    });
    expect(servidor.pedidos[0]!.cuerpo).toStrictEqual({ hasta: 3 });
  });

  it('ninguna: la lista vacía y `hasta` en 0', async () => {
    await expect(ver()).resolves.toEqual({
      estado: 'listo',
      datos: { ventas: [], nuevas: 0, hasta: 0, hay_mas: false },
    });
  });

  it('CA-22 · un motivo o un medio de pago que la app no conoce no dejan sin lista', async () => {
    const rara = unaMarcada(1, { medio: 'cripto' as 'tarjeta' }, [DESCONOCIDO, HORA_CORREGIDA]);
    servidor.marcadas = [rara];
    await expect(ver()).resolves.toMatchObject({
      estado: 'listo',
      datos: { ventas: [comoLlega(rara)] },
    });
  });

  it.each(FUNCIONES)('%s: cada rechazo trae su mensaje', async (_, operacion, llamar) => {
    const rechazos: [number, string, string][] = [
      [401, 'sesion_cerrada', SOLO_DEL_SERVIDOR],
      [403, 'solo_dueno', MENSAJE.soloDueno],
      [404, 'venta_no_existe', MENSAJE.ventaNoExiste],
      [503, 'no_disponible', MENSAJE.noDisponible],
    ];
    for (const [status, codigo, mensaje] of rechazos) {
      servidor.responder(operacion, error(status, codigo, mensaje));
      await expect(llamar()).resolves.toEqual({ estado: 'rechazado', codigo, mensaje });
    }
  });

  const LISTA = { ventas: [comoLlega(unaMarcada(1))], nuevas: 1, hasta: 1, hay_mas: false };
  const con = (cambios: object): Respuesta => ({ status: 200, cuerpo: { ...LISTA, ...cambios } });
  const conVenta = (cambios: object) =>
    con({ ventas: [{ ...LISTA.ventas[0], ...cambios }] });
  const conMotivo = (motivo: object) => conVenta({ motivos: [motivo] });
  const EN_LAS_DOS: [string, Respuesta][] = [
    ['una página web', { status: 200, texto: '<html></html>' }],
    ['un 204', { status: 204 }],
    ['un 500 sin formato', { status: 500, texto: 'error' }],
    ['`nuevas` en texto', con({ nuevas: '3' })],
    ['sin `nuevas`', con({ nuevas: undefined })],
  ];

  it.each<[string, Respuesta]>([
    ...EN_LAS_DOS,
    ['sin lista', con({ ventas: undefined })],
    ['una lista que no es lista', con({ ventas: 'no' })],
    ['sin `hasta`', con({ hasta: undefined })],
    ['un `hasta` con decimales', con({ hasta: 1.5 })],
    ['sin `hay_mas`', con({ hay_mas: undefined })],
    ['una venta a medias', conVenta({ venta: { ...LISTA.ventas[0]!.venta, total: undefined } })],
    ['una que no dice si es nueva', conVenta({ nueva: undefined })],
    ['una sin motivos', conVenta({ motivos: undefined })],
    ['un motivo que no es un motivo', conMotivo({ cierre: 5 })],
    ['un cierre sin hora', conMotivo({ ...TRAS_UN_CIERRE, cierre: undefined })],
    ['una hora en texto', conMotivo({ ...HORA_CORREGIDA, hora_celular: 'ayer' })],
    ['un declarado con decimales', conMotivo({ ...TOTAL_DISTINTO, declarado: 1.5 })],
    ['un precio sin productos', conMotivo({ ...PRECIO_DISTINTO, productos: undefined })],
    ['un producto sin nombre', conMotivo({ ...LLEGO_TRAS_CONTAR, productos: [{ cantidad: 2 }] })],
    ['un `mas` en texto', conMotivo({ ...LLEGO_TRAS_CONTAR, mas: 'uno' })],
  ])('ventasMarcadas: %s da «sin_conexion»', async (_, respuesta) => {
    servidor.responder('ver_ventas_marcadas', respuesta);
    await expect(ver()).resolves.toEqual({ estado: 'sin_conexion' });
  });

  it.each(EN_LAS_DOS)('revisarMarcadas: %s da «sin_conexion»', async (_, respuesta) => {
    servidor.responder('revisar_ventas_marcadas', respuesta);
    await expect(revisar()).resolves.toEqual({ estado: 'sin_conexion' });
  });

  describe.each(FUNCIONES)('%s', (_, operacion, llamar) => {
    it('sin red no lanza, y no deja ver el token', async () => {
      servidor.responder(operacion, 'sin_conexion');
      await expect(llamar()).resolves.toEqual({ estado: 'sin_conexion' });
      expect(expuestoEnAlgunLado(TOKEN)).toEqual([]);
      expect(servidor.pedidos.filter((p) => p.url.includes(TOKEN))).toEqual([]);
    });

    it('espera 10 segundos y no más', async () => {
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

describe('CA-20 · al vender, un rechazo que la app no conoce', () => {
  const UNA = datosDe(450, [[LECHE, 1]], EL_23, YAPE);
  const vende = (datos: DatosVenta = UNA) => vender(URL_BASE, TOKEN, ID, datos);
  const FRASE = 'Actualiza la app: esta venta ya no se puede recibir así.';

  it.each([400, 402, 403, 404, 409, 410, 418, 422])(
    'con %i, código y mensaje, vale como `venta_invalida` con ese mensaje',
    async (status) => {
      servidor.responder('vender', error(status, 'motivo_del_futuro', FRASE));
      await expect(vende()).resolves.toStrictEqual({
        estado: 'rechazado',
        codigo: 'venta_invalida',
        mensaje: FRASE,
      });
    },
  );

  it.each<[string, Respuesta]>([
    ['un 401', error(401, 'motivo_del_futuro', FRASE)],
    ['un 429', error(429, 'motivo_del_futuro', FRASE)],
    ['un 500', error(500, 'motivo_del_futuro', FRASE)],
    ['un 503', error(503, 'motivo_del_futuro', FRASE)],
    ['un 422 sin mensaje', { status: 422, cuerpo: { codigo: 'motivo_del_futuro' } }],
    ['un 422 sin código', { status: 422, cuerpo: { mensaje: FRASE } }],
    ['un 422 con un código que no es texto', { status: 422, cuerpo: { codigo: 7, mensaje: FRASE } }],
    ['una página web con 403', { status: 403, texto: '<html></html>' }],
    ['una página web con 404', { status: 404, texto: '<html></html>' }],
  ])('%s no: sigue «inesperada» y se vuelve a enviar', async (_, respuesta) => {
    servidor.responder('vender', respuesta);
    await expect(vende()).resolves.toEqual({ estado: 'inesperada' });
  });

  it('solo al vender: al ver una venta sigue siendo como no tener conexión', async () => {
    servidor.responder('ver_venta', error(410, 'motivo_del_futuro', FRASE));
    await expect(verVenta(URL_BASE, TOKEN, ID)).resolves.toEqual({ estado: 'sin_conexion' });
  });

  it('CA-19 · fuera de plazo es `venta_invalida` con el mensaje del servidor', async () => {
    servidor.cerrarEste(SOLO_DEL_SERVIDOR, TOKEN);
    servidor.fueraDePlazo.add(ID);
    await expect(vende()).resolves.toStrictEqual({
      estado: 'rechazado',
      codigo: 'venta_invalida',
      mensaje: 'Esta venta se hizo más de 3 días después de cerrarse la sesión de este celular.',
    });
  });
});

describe('CA-5 · lo que contesta el servidor simulado a un token cerrado', () => {
  const FIADA = datosDe(900, [[LECHE, 2]], EL_23, fiadoA(CARMEN));
  const vende = (datos = FIADA) => vender(URL_BASE, TOKEN, ID, datos);
  beforeEach(() => servidor.cerrarEste(SOLO_DEL_SERVIDOR, TOKEN));

  it('un fiado entra sin productos ni cliente, y la deuda y el stock se mueven una vez', async () => {
    const entro = { estado: 'listo', datos: { id: ID, total: 900, productos: [] } };
    await expect(vende()).resolves.toEqual(entro);
    await expect(vende()).resolves.toEqual(entro);
    expect(servidor.cliente(CARMEN.id).deuda).toBe(2150);
    expect(servidor.producto(LECHE.id).stock).toBe(22);
    expect(servidor.ventas()).toHaveLength(1);
  });

  it('la respuesta se pudo perder después de guardarla', async () => {
    servidor.responder('vender', 'se_pierde');
    await expect(vende()).resolves.toEqual({ estado: 'sin_conexion' });
    expect(servidor.ventas()).toHaveLength(1);
  });

  it('las demás rutas dan 401, y tras cambiar el PIN también vender', async () => {
    const cerrada = {
      estado: 'rechazado',
      codigo: 'sesion_cerrada',
      mensaje: SOLO_DEL_SERVIDOR,
    };
    await expect(verVenta(URL_BASE, TOKEN, ID)).resolves.toEqual(cerrada);
    servidor.olvidarToken(TOKEN);
    await expect(vende()).resolves.toEqual(cerrada);
    expect(servidor.ventas()).toEqual([]);
  });

  it.each<[string, unknown]>([
    ['de otra persona', LUCIA],
    ['a medias', { ...CARMEN, deuda: undefined }],
  ])('un fiado con un cliente %s sigue sin decir nada de esa venta', async (_, cliente) => {
    servidor.responder('vender', {
      status: 201,
      cuerpo: { id: ID, total: 900, productos: [], cliente },
    });
    await expect(vende()).resolves.toEqual({ estado: 'inesperada' });
  });
});
