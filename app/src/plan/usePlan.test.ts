// `usePlan` (spec 022, CA-15, CA-20 y CA-21; contrato/valores.md, «En el celular»): cuándo pide el plan, cuándo
// deja de pedirlo y qué hace con una respuesta tardía. Lo usa una pantalla vacía, como a `useMarcadas`.
import type { SesionAbierta } from '@mi-bodega/cliente';
import { router } from 'expo-router';
import { act, renderRouter } from 'expo-router/testing-library';

import {
  almacen,
  avanzar,
  cambiarEstado,
  error,
  expuestoEnAlgunLado,
  guardarSesion,
  MENSAJE,
  OTRO_TOKEN,
  prepararCelular,
  TOKEN,
} from '../acceso/tests/apoyo';
import { SOLO_DEL_SERVIDOR } from '../acceso/tests/celulares';
import { AL_DIA, EN_GRACIA, RECIEN_BASICO, TERMINA_PRONTO, VENCIDA } from '../acceso/tests/plan';
import { cerrarApp, correr, enElArchivo, SESION } from '../productos/tests/catalogo';
import { useCatalogo } from '../productos/useCatalogo';
import { HOY } from '../ventas/tests/pantallas';
import { irA, laVenta } from '../ventas/tests/ventas';
import { enterarse, type PlanQueSeVe, usarPlan } from './tests/apoyo';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
let ultimo: PlanQueSeVe;
beforeEach(() => {
  jest.useFakeTimers();
  irA(HOY);
  servidor = prepararCelular();
  servidor.suscripcion = TERMINA_PRONTO;
  guardarSesion();
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  expect(expuestoEnAlgunLado(TOKEN)).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

async function abrir() {
  const usePlan = usarPlan();
  function Pantalla() {
    useCatalogo();
    ultimo = usePlan();
    return null;
  }
  const app = await renderRouter({
    index: Pantalla,
    otra: Pantalla,
    vacia: () => null,
    ingreso: () => null,
  });
  await correr();
  return app;
}
const ir = async (como: () => void) => {
  await act(como);
  await correr();
};
const pedidos = () => servidor.de('ver_suscripcion').length;
async function volver(segundos: number) {
  await cambiarEstado('background');
  irA(Date.now() + segundos * 1000);
  await cambiarEstado('active');
  await correr();
}

describe('cuándo se pide', () => {
  it('al mostrar la pantalla, con el token; mientras llega está «cargando»', async () => {
    const soltar = servidor.retener('ver_suscripcion');
    await abrir();
    expect(ultimo).toMatchObject({ plan: null, estado: 'cargando' });
    soltar('normal');
    await correr();
    expect(ultimo).toMatchObject({ plan: TERMINA_PRONTO, estado: 'listo' });
    expect(servidor.de('ver_suscripcion').map((p) => p.autorizacion)).toEqual([`Bearer ${TOKEN}`]);
  });

  it('de una pantalla a otra es el mismo, y no se pide más de una vez por minuto', async () => {
    await abrir();
    await ir(() => router.push('/otra'));
    await ir(() => router.back());
    expect(ultimo.plan).toEqual(TERMINA_PRONTO);
    expect(pedidos()).toBe(1);
    await avanzar(60_000);
    servidor.suscripcion = RECIEN_BASICO;
    await ir(() => router.push('/otra'));
    expect(pedidos()).toBe(2);
    expect(ultimo.plan).toEqual(RECIEN_BASICO);
  });

  it('CA-20 · al volver a la app, con el mismo límite', async () => {
    await abrir();
    await volver(30);
    expect(pedidos()).toBe(1);
    servidor.suscripcion = RECIEN_BASICO;
    await volver(31);
    expect(pedidos()).toBe(2);
    expect(ultimo).toMatchObject({ plan: RECIEN_BASICO, estado: 'listo' });
  });

  it('CA-20 · si cambió `solo_ver`, sin esperar el minuto: al vencer y al activar', async () => {
    servidor.suscripcion = EN_GRACIA;
    await abrir();
    servidor.vence(VENCIDA);
    await enterarse();
    expect(pedidos()).toBe(2);
    expect(ultimo.plan).toEqual(VENCIDA);
    servidor.activan(RECIEN_BASICO);
    await enterarse();
    expect(pedidos()).toBe(3);
    expect(ultimo.plan).toEqual(RECIEN_BASICO);
    // Si no cambió, sigue el límite: bajar la lista no lo pide.
    await avanzar(300_000);
    expect(pedidos()).toBe(3);
  });

  it('`refrescar` lo pide siempre', async () => {
    await abrir();
    servidor.suscripcion = AL_DIA;
    await ir(() => ultimo.refrescar());
    expect(pedidos()).toBe(2);
    expect(ultimo.plan).toEqual(AL_DIA);
  });

  it('CA-15 · con el reloj del celular 2 años atrás se vuelve a pedir, y dice lo mismo', async () => {
    await abrir();
    irA(HOY - 730 * 86_400_000);
    await ir(() => router.push('/otra'));
    expect(pedidos()).toBe(2);
    expect(ultimo.plan).toEqual(TERMINA_PRONTO);
  });
});

describe('cuando no llega', () => {
  it.each([
    ['sin internet', 'sin_conexion' as const],
    ['con un 503', error(503, 'no_disponible', MENSAJE.noDisponible)],
  ])('%s: no se sabe; al volver a pedirlo, sí', async (_, respuesta) => {
    servidor.responder('ver_suscripcion', respuesta);
    await abrir();
    expect(ultimo).toMatchObject({ plan: null, estado: 'sin_conexion' });
    await ir(() => ultimo.refrescar());
    expect(ultimo).toMatchObject({ plan: TERMINA_PRONTO, estado: 'listo' });
  });

  it('si ya se sabía y el pedido siguiente no llega, lo dice: el de antes ya no vale para avisar', async () => {
    await abrir();
    servidor.responder('ver_suscripcion', 'sin_conexion');
    await volver(61);
    expect(ultimo.estado).toBe('sin_conexion');
  });

  it('`mensaje` es el del servidor, tal cual, y solo cuando no es el dueño', async () => {
    const soltar = servidor.retener('ver_suscripcion');
    await abrir();
    expect(ultimo).toMatchObject({ estado: 'cargando', mensaje: null });
    soltar(error(503, 'no_disponible', MENSAJE.noDisponible));
    await correr();
    expect(ultimo).toMatchObject({ estado: 'sin_conexion', mensaje: null });
    await ir(() => ultimo.refrescar());
    expect(ultimo).toMatchObject({ estado: 'listo', mensaje: null });
    servidor.responder('ver_suscripcion', error(403, 'solo_dueno', SOLO_DEL_SERVIDOR));
    await ir(() => ultimo.refrescar());
    expect(ultimo).toMatchObject({
      plan: null,
      estado: 'no_es_dueno',
      mensaje: SOLO_DEL_SERVIDOR,
    });
  });

  it('a quien no es el dueño no se le dice nada, y no se vuelve a pedir en esa sesión', async () => {
    servidor.esVendedor = true;
    await abrir();
    expect(ultimo).toMatchObject({ plan: null, estado: 'no_es_dueno' });
    await volver(120);
    await ir(() => router.push('/otra'));
    servidor.vence(VENCIDA);
    await enterarse();
    expect(pedidos()).toBe(1);
    expect(ultimo).toMatchObject({ plan: null, estado: 'no_es_dueno' });
  });
});

describe('CA-21 · no queda nada del plan anterior', () => {
  const NUEVA: SesionAbierta = { ...SESION, token: OTRO_TOKEN };
  async function entraOtra() {
    almacen.set('sesion', JSON.stringify(NUEVA));
    await act(() => void laVenta().abrirVentas(NUEVA));
    await correr();
  }

  it('al entrar otra cuenta, no se ve el de antes mientras llega el suyo', async () => {
    await abrir();
    const soltar = servidor.retener('ver_suscripcion');
    await entraOtra();
    expect(ultimo).toMatchObject({ plan: null, estado: 'cargando' });
    servidor.suscripcion = RECIEN_BASICO;
    soltar('normal');
    await correr();
    expect(ultimo.plan).toEqual(RECIEN_BASICO);
    expect(servidor.de('ver_suscripcion').at(-1)!.autorizacion).toBe(`Bearer ${OTRO_TOKEN}`);
  });

  it('una respuesta tardía de la cuenta anterior se descarta', async () => {
    const soltar = servidor.retener('ver_suscripcion');
    await abrir();
    servidor.suscripcion = RECIEN_BASICO;
    await entraOtra();
    expect(ultimo.plan).toEqual(RECIEN_BASICO);
    soltar({ status: 200, cuerpo: VENCIDA });
    await correr();
    expect(ultimo).toMatchObject({ plan: RECIEN_BASICO, estado: 'listo' });
  });

  it('el 403 de la anterior no deja sin su plan al dueño que entra', async () => {
    servidor.esVendedor = true;
    await abrir();
    servidor.esVendedor = false;
    await entraOtra();
    expect(ultimo).toMatchObject({ plan: TERMINA_PRONTO, estado: 'listo' });
  });

  it('de la misma cuenta, vale la del último pedido y no la que llega tarde', async () => {
    servidor.vence(VENCIDA);
    const soltar = servidor.retener('ver_suscripcion');
    await abrir();
    servidor.activan(RECIEN_BASICO);
    await enterarse();
    expect(ultimo.plan).toEqual(RECIEN_BASICO);
    soltar({ status: 200, cuerpo: VENCIDA });
    await correr();
    expect(ultimo.plan).toEqual(RECIEN_BASICO);
  });

  it('vive en memoria: nada de él queda guardado', async () => {
    await abrir();
    expect(ultimo.plan).toEqual(TERMINA_PRONTO);
    expect([enElArchivo(), ...almacen.values()].join()).not.toMatch(/2027|negocio/);
  });
});

it('con la sesión cerrada, a «Ingreso» como en las demás', async () => {
  servidor.responder('ver_suscripcion', error(401, 'sesion_cerrada', SOLO_DEL_SERVIDOR));
  const app = await abrir();
  await avanzar(500);
  expect(app.getPathname()).toBe('/ingreso');
  expect(almacen.has('sesion')).toBe(false);
});
