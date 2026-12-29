// `verSuscripcion`, y `solo_ver` en `bajarProductos` (spec 022, CA-1 y CA-14; contrato/valores.md, «Rutas»,
// «Errores» y «`MiSuscripcion`»).
import { bajarProductos, registrarPago } from '@mi-bodega/cliente';

import { error, expuestoEnAlgunLado, MENSAJE, prepararCelular, TOKEN, uuid } from '../acceso/tests/apoyo';
import { EN_GRACIA, EN_PRUEBA, RECIEN_BASICO, TERMINA_PRONTO, VENCIDA } from '../acceso/tests/plan';
import { productos } from '../productos/tests/datos';
import { pedirElPlan } from './tests/apoyo';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

const URL_BASE = 'http://servidor.prueba';
const pedir = () => pedirElPlan(URL_BASE, TOKEN);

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

describe('CA-1 · verSuscripcion', () => {
  it.each([
    ['en prueba', EN_PRUEBA],
    ['activa', TERMINA_PRONTO],
    ['en gracia', EN_GRACIA],
    ['en «Solo ver»', VENCIDA],
    ['recién activada', RECIEN_BASICO],
  ])('%s: la pide con el token y la entrega como llegó', async (_, suscripcion) => {
    servidor.suscripcion = suscripcion;
    await expect(pedir()).resolves.toStrictEqual({ estado: 'listo', datos: suscripcion });
    expect(servidor.pedidos).toHaveLength(1);
    expect(servidor.pedidos[0]).toMatchObject({
      metodo: 'GET',
      url: `${URL_BASE}/v1/dueno/suscripcion`,
      autorizacion: `Bearer ${TOKEN}`,
      cuerpo: null,
    });
  });

  it('«quedan» puede no venir', async () => {
    const sinQuedan = { ...VENCIDA };
    delete sinQuedan.quedan;
    servidor.responder('ver_suscripcion', { status: 200, cuerpo: sinQuedan });
    await expect(pedir()).resolves.toEqual({ estado: 'listo', datos: sinQuedan });
  });

  it.each<[string, object]>([
    ['sin el plan', { plan: undefined }],
    ['con un plan que no se conoce', { plan: 'oro' }],
    ['con un estado que no se conoce', { estado: 'pausada' }],
    ['sin el último día', { ultimo_dia: undefined }],
    ['con una fecha que no es un día', { ultimo_dia: 'pronto' }],
    ['sin hasta cuándo vende', { vende_hasta: null }],
    ['con «quedan» en texto', { quedan: '5' }],
    ['sin «cambio_hoy»', { cambio_hoy: undefined }],
  ])('una respuesta %s da «sin_conexion»: no se muestra a medias', async (_, cambios) => {
    servidor.responder('ver_suscripcion', { status: 200, cuerpo: { ...VENCIDA, ...cambios } });
    await expect(pedir()).resolves.toEqual({ estado: 'sin_conexion' });
  });

  it.each<[number, string, string]>([
    [401, 'sesion_cerrada', MENSAJE.sesionCerrada],
    [403, 'solo_dueno', MENSAJE.soloDueno],
    [503, 'no_disponible', MENSAJE.noDisponible],
  ])('%i %s da «rechazado»', async (status, codigo, mensaje) => {
    servidor.responder('ver_suscripcion', error(status, codigo, mensaje));
    await expect(pedir()).resolves.toStrictEqual({ estado: 'rechazado', codigo, mensaje });
  });

  it('sin red, o con un servidor de antes de la 022, da «sin_conexion» y no lanza', async () => {
    servidor.responder('ver_suscripcion', 'sin_conexion');
    await expect(pedir()).resolves.toEqual({ estado: 'sin_conexion' });
    servidor.sinPlan = true;
    await expect(pedir()).resolves.toEqual({ estado: 'sin_conexion' });
  });
});

describe('CA-14 · lo que dice la lista de productos', () => {
  const bajar = () => bajarProductos(URL_BASE, TOKEN, 0);

  it.each([true, false])('`solo_ver: %s` llega tal cual', async (solo_ver) => {
    const cuerpo = { productos: productos(2), hay_mas: false, solo_ver };
    servidor.responder('listar_productos', { status: 200, cuerpo });
    await expect(bajar()).resolves.toStrictEqual({ estado: 'listo', datos: cuerpo });
  });

  it('una respuesta de un servidor anterior, sin `solo_ver`, vale `false`', async () => {
    servidor.sinPlan = true;
    servidor.productos = productos(2);
    await expect(bajar()).resolves.toStrictEqual({
      estado: 'listo',
      datos: { productos: productos(2), hay_mas: false, solo_ver: false },
    });
  });

  it('el 403 `solo_ver` se entiende, con su mensaje', async () => {
    servidor.responder('registrar_pago', error(403, 'solo_ver', MENSAJE.soloVer));
    await expect(
      registrarPago(URL_BASE, TOKEN, uuid(1), uuid(2), { monto: 1000, medio: 'efectivo' }),
    ).resolves.toStrictEqual({
      estado: 'rechazado',
      codigo: 'solo_ver',
      mensaje:
        'Tu bodega está en «Solo ver»: puedes mirar todo, pero no anotar nada nuevo.',
    });
  });
});
