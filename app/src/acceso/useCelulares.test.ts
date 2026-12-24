// `useCelulares` (spec 013, plan.md, «Contratos»): cuándo pide la lista, qué deja al cerrar y qué hace
// con una respuesta tardía (CA-19, CA-20 y CA-23). Lo usa una pantalla vacía.
import { type SesionAbierta, SIN_CONEXION } from '@mi-bodega/cliente';
import { router } from 'expo-router';
import { act, renderRouter } from 'expo-router/testing-library';
import { useState } from 'react';

import { cerrarApp, correr, SESION } from '../productos/tests/catalogo';
import { useCatalogo } from '../productos/useCatalogo';
import { irA, terminar } from '../ventas/tests/ventas';
import {
  almacen,
  avanzar,
  error,
  expuestoEnAlgunLado,
  guardarSesion,
  MENSAJE,
  OTRO_TOKEN,
  prepararCelular,
  TOKEN,
} from './tests/apoyo';
import {
  type AlCerrar,
  EL_23,
  ESTE,
  idDeCelular,
  LLENA,
  type LosCelulares,
  losRecados,
  MOTO,
  REDMI,
  SOLO_DEL_SERVIDOR,
  TRES,
  usarCelulares,
} from './tests/celulares';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('./tests/apoyo')>('./tests/apoyo').almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('./tests/apoyo')>('./tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
let sesion: SesionAbierta | null;
let ultimo: LosCelulares;
let ponerSesion: (otra: SesionAbierta) => void;
let motivos: (string | undefined)[];

beforeEach(() => {
  jest.useFakeTimers();
  irA(EL_23);
  servidor = prepararCelular();
  servidor.celulares = TRES;
  sesion = SESION;
  motivos = [];
  guardarSesion();
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  expect(expuestoEnAlgunLado(TOKEN)).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

function Pantalla() {
  useCatalogo();
  const [suya, setSuya] = useState(sesion);
  ponerSesion = setSuya;
  ultimo = usarCelulares()(suya);
  return null;
}
function Ingreso() {
  motivos.push(losRecados().useRecado('cierre'));
  return null;
}
async function abrir() {
  const app = await renderRouter({ index: Pantalla, otra: () => null, ingreso: Ingreso });
  await correr();
  return app;
}
const pedidas = () => servidor.de('ver_celulares').length;
const cierres = () => servidor.de('cerrar_celular').map((p) => p.ruta.split('/').pop());
/** Dentro de un objeto: así quien llama no espera también la respuesta. */
async function cerrar(id: string) {
  let cerrando: Promise<AlCerrar> | undefined;
  await act(() => {
    cerrando = ultimo.cerrar(id);
  });
  return { cerrando: cerrando! };
}
const cerrarYa = async (id: string) => terminar((await cerrar(id)).cerrando);
const ir = async (como: () => void) => {
  await act(como);
  await correr();
};

describe('la lista', () => {
  it('se pide al abrir la pantalla; mientras llega no hay ni lista ni falla', async () => {
    const soltar = servidor.retener('ver_celulares');
    await abrir();
    expect(ultimo).toMatchObject({ lista: null, fallo: null });
    soltar('normal');
    await correr();
    expect(ultimo).toMatchObject({ lista: { celulares: TRES, tope: 5 }, fallo: null });
    expect(servidor.de('ver_celulares')[0]).toMatchObject({ autorizacion: `Bearer ${TOKEN}` });
  });

  it('sin sesión todavía no se pide nada', async () => {
    sesion = null;
    await abrir();
    expect(pedidas()).toBe(0);
    expect(ultimo).toMatchObject({ lista: null, fallo: null });
  });

  it('se pide otra vez al volver a la pantalla, y se ve la de ahora', async () => {
    await abrir();
    const antes = pedidas();
    await ir(() => router.push('/otra'));
    servidor.celulares = LLENA;
    await ir(() => router.back());
    expect(pedidas()).toBe(antes + 1);
    expect(ultimo.lista).toEqual({ celulares: LLENA, tope: 5 });
  });

  it('CA-20 · sin internet lo dice; al volver, llega sola', async () => {
    servidor.cortado = true;
    await abrir();
    expect(ultimo).toMatchObject({ lista: null, fallo: SIN_CONEXION });
    servidor.cortado = false;
    await avanzar(31_000);
    expect(ultimo).toMatchObject({ lista: { celulares: TRES, tope: 5 }, fallo: null });
  });

  it('si la señal se va y vuelve con la lista a la vista, se pide la de ahora', async () => {
    await abrir();
    servidor.cortado = true;
    await avanzar(31_000);
    expect(ultimo.lista).toEqual({ celulares: TRES, tope: 5 });
    servidor.celulares = LLENA;
    servidor.cortado = false;
    await avanzar(31_000);
    expect(ultimo.lista).toEqual({ celulares: LLENA, tope: 5 });
  });

  it('con un 503, su mensaje; `reintentar` la trae', async () => {
    servidor.responder('ver_celulares', error(503, 'no_disponible', MENSAJE.noDisponible));
    await abrir();
    expect(ultimo).toMatchObject({ lista: null, fallo: MENSAJE.noDisponible });
    await act(() => ultimo.reintentar());
    await correr();
    expect(ultimo).toMatchObject({ lista: { celulares: TRES, tope: 5 }, fallo: null });
  });

  it('CA-23 · con la sesión cerrada, al ingreso con el mensaje del servidor', async () => {
    servidor.responder('ver_celulares', error(401, 'sesion_cerrada', SOLO_DEL_SERVIDOR));
    const app = await abrir();
    await avanzar(500);
    expect(app.getPathname()).toBe('/ingreso');
    expect(motivos[0]).toBe(SOLO_DEL_SERVIDOR);
    expect(almacen.has('sesion')).toBe(false);
  });
});

describe('CA-19 · cerrar', () => {
  it('«cerrado», y vale la lista de la respuesta sin pedir otra', async () => {
    await abrir();
    const antes = pedidas();
    await expect(cerrarYa(REDMI.id)).resolves.toEqual({ estado: 'cerrado' });
    expect(cierres()).toEqual([REDMI.id]);
    expect(ultimo).toMatchObject({ lista: { celulares: [ESTE, MOTO], tope: 5 }, fallo: null });
    expect(pedidas()).toBe(antes);
  });

  it('dos toques hacen un solo pedido', async () => {
    await abrir();
    const soltar = servidor.retener('cerrar_celular');
    await act(() => {
      void ultimo.cerrar(REDMI.id);
      void ultimo.cerrar(REDMI.id);
    });
    await cerrar(REDMI.id);
    await correr();
    expect(cierres()).toEqual([REDMI.id]);
    soltar('normal');
    await correr();
    expect(cierres()).toEqual([REDMI.id]);
    expect(ultimo.lista?.celulares).toEqual([ESTE, MOTO]);
  });

  it.each(['sin_conexion', 'se_pierde'] as const)(
    'sin respuesta (%s) lo dice con su texto, y repetir sirve',
    async (como) => {
      await abrir();
      servidor.responder('cerrar_celular', como);
      await expect(cerrarYa(REDMI.id)).resolves.toEqual({
        estado: 'fallo',
        mensaje: 'No hay conexión con el servidor. Toca «Sí, cerrar» otra vez.',
      });
      await expect(cerrarYa(REDMI.id)).resolves.toEqual({ estado: 'cerrado' });
      expect(ultimo.lista?.celulares).toEqual([ESTE, MOTO]);
    },
  );

  it.each([
    [403, 'solo_dueno', MENSAJE.soloDueno, 'fallo'],
    [503, 'no_disponible', MENSAJE.noDisponible, 'fallo'],
    [404, 'celular_no_existe', MENSAJE.celularNoExiste, 'no_existe'],
  ])('con %i, el mensaje del servidor', async (status, codigo, mensaje, estado) => {
    await abrir();
    servidor.responder('cerrar_celular', error(status, codigo, mensaje));
    await expect(cerrarYa(REDMI.id)).resolves.toEqual({ estado, mensaje });
    expect(ultimo.lista?.celulares).toHaveLength(3);
  });

  it('CA-23 · si a este lo cerraron antes: «cerrada», y al ingreso con su mensaje', async () => {
    const app = await abrir();
    servidor.cerrarEste(SOLO_DEL_SERVIDOR);
    await expect(cerrarYa(REDMI.id)).resolves.toEqual({ estado: 'cerrada' });
    await avanzar(500);
    expect(app.getPathname()).toBe('/ingreso');
    expect(motivos[0]).toBe(SOLO_DEL_SERVIDOR);
    expect(almacen.has('sesion')).toBe(false);
    expect(servidor.celulares).toEqual([REDMI, MOTO]);
  });
});

describe('CA-23 · una respuesta de otra sesión se descarta', () => {
  const NUEVA = { ...SESION, token: OTRO_TOKEN };
  const AJENOS = { celulares: [{ ...ESTE, id: idDeCelular(70), modelo: 'De antes' }], tope: 5 };

  /** La pantalla sigue y la persona ya entró otra vez. */
  async function entraOtraVez() {
    almacen.set('sesion', JSON.stringify(NUEVA));
    await ir(() => ponerSesion(NUEVA));
  }

  it('la lista', async () => {
    const soltar = servidor.retener('ver_celulares');
    await abrir();
    await entraOtraVez();
    expect(ultimo.lista?.celulares).toEqual(TRES);
    soltar({ status: 200, cuerpo: AJENOS });
    await correr();
    expect(ultimo.lista?.celulares).toEqual(TRES);
  });

  it('la de cerrar', async () => {
    await abrir();
    const soltar = servidor.retener('cerrar_celular');
    await cerrar(REDMI.id);
    await entraOtraVez();
    soltar({ status: 200, cuerpo: AJENOS });
    await correr();
    expect(ultimo.lista?.celulares).toEqual(TRES);
  });

  it('un 401 tardío no cierra la nueva ni la saca de la pantalla', async () => {
    const soltar = servidor.retener('ver_celulares');
    const app = await abrir();
    await entraOtraVez();
    soltar(error(401, 'sesion_cerrada', SOLO_DEL_SERVIDOR));
    await avanzar(500);
    expect(app.getPathname()).toBe('/');
    expect(almacen.get('sesion')).toBe(JSON.stringify(NUEVA));
    expect(motivos).toEqual([]);
  });
});
