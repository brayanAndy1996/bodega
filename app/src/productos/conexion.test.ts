// Desde cuándo no hay internet: la tabla `conexion` de `catalogo.db` (spec 007, CA-11, CA-12,
// CA-13, CA-17 y CA-23; plan.md, «Valores exactos»). Solo el catálogo; lo que se decide con estas
// horas está en `ventas/permiso.test.ts` y `ventas/tres-dias.test.ts`.
import {
  avanzar,
  error,
  MENSAJE,
  prepararCelular,
  type Respuesta,
} from '../acceso/tests/apoyo';
import { falla, recibido } from '../tests/expo-sqlite';
import { actualizarCatalogo, cerrarCatalogo, suscribirCatalogo, verCatalogo } from './catalogo';
import {
  abrirComo,
  AJENA,
  cerrarApp,
  correr,
  enMemoria,
  ensuciarArchivo,
  escribirCatalogoAnterior,
  reabrir,
  salirDeLaCuenta,
  SESION,
} from './tests/catalogo';
import { conexionGuardada, DIA, HORA, LUNES, MINUTO } from './tests/conexion';
import { productos, unProducto } from './tests/datos';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  jest.useFakeTimers({ now: LUNES });
  servidor = prepararCelular();
  servidor.productos = productos(3);
});
afterEach(async () => {
  cerrarCatalogo();
  await correr();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const NO_DISPONIBLE = error(503, 'no_disponible', MENSAJE.noDisponible);
const conexion = () => verCatalogo().conexion;

/** Un intento de bajada a esa hora. El reloj queda quieto ahí hasta que termina. */
async function intentar(hora: number, respuesta?: Respuesta) {
  jest.setSystemTime(hora);
  if (respuesta) servidor.responder('listar_productos', respuesta);
  void actualizarCatalogo();
  await avanzar(0);
  await avanzar(0);
}

/** Con la lista bajada el lunes a las 4:15 p. m. */
async function desdeElLunes() {
  await abrirComo();
  await intentar(LUNES);
  expect(conexion()).toEqual({ lista: LUNES, contacto: LUNES, visto: LUNES });
}

/** Lo que cuenta como respuesta y lo que no. */
const SIN_RESPUESTA: [string, Respuesta][] = [
  ['la red falla', 'sin_conexion'],
  ['la respuesta se pierde', 'se_pierde'],
  ['contesta una página web con 200', { status: 200, texto: '<html>Ingresa tu habitación</html>' }],
  ['contesta un aviso del wifi con 200', { status: 200, cuerpo: { ok: true } }],
  ['contesta un 500 sin formato', { status: 500, texto: 'error' }],
  ['contesta un 401 de un intermediario', { status: 401, texto: 'login' }],
  ['contesta un código que no está en el contrato', error(503, 'mantenimiento', 'Volvemos.')],
];
const RECHAZOS: [string, Respuesta][] = [
  ['503', NO_DISPONIBLE],
  ['429', error(429, 'conexion_frenada', MENSAJE.conexionFrenada, 60)],
  ['400', error(400, 'pedido_invalido', 'La app envió algo que el servidor no entiende.')],
];

describe('cada intento de bajada', () => {
  it('antes del primero no se sabe', async () => {
    servidor.retener('listar_productos');
    await abrirComo();
    expect(conexion()).toBeNull();
    expect(conexionGuardada()).toEqual([]);
  });

  it('bien: las tres horas son la de ahora', async () => {
    await desdeElLunes();
    await intentar(LUNES + HORA);
    const ahora = LUNES + HORA;
    expect(conexion()).toEqual({ lista: ahora, contacto: ahora, visto: ahora });
  });

  it('CA-17 · bien, aunque no haya nada nuevo: la lista es de ahora', async () => {
    await desdeElLunes();
    await intentar(LUNES + 20 * MINUTO, { status: 200, cuerpo: { productos: [], hay_mas: false } });
    expect(conexion()?.lista).toBe(LUNES + 20 * MINUTO);
  });

  it.each(RECHAZOS)('CA-12 · con %s hubo contacto, y la lista sigue siendo la de antes', async (_, respuesta) => {
    await desdeElLunes();
    const ahora = LUNES + 5 * HORA;
    await intentar(ahora, respuesta);
    expect(verCatalogo().fallo).toMatchObject({ estado: 'rechazado' });
    expect(conexion()).toEqual({ lista: LUNES, contacto: ahora, visto: ahora });
  });

  it.each(SIN_RESPUESTA)('CA-12 · si %s, no hubo contacto', async (_, respuesta) => {
    await desdeElLunes();
    const ahora = LUNES + 5 * HORA;
    await intentar(ahora, respuesta);
    expect(verCatalogo().fallo).toEqual({ estado: 'sin_conexion' });
    expect(conexion()).toEqual({ lista: LUNES, contacto: LUNES, visto: ahora });
  });

  it('CA-12 · tampoco si no contesta en 10 segundos', async () => {
    await desdeElLunes();
    await intentar(LUNES + HORA, 'colgado');
    // Mientras espera no se anota nada.
    expect(conexion()).toEqual({ lista: LUNES, contacto: LUNES, visto: LUNES });
    await avanzar(10_100);
    expect(conexion()).toMatchObject({ lista: LUNES, contacto: LUNES });
    expect(conexion()!.visto).toBeGreaterThanOrEqual(LUNES + HORA + 10_000);
    expect(conexion()!.visto).toBeLessThanOrEqual(LUNES + HORA + 10_100);
  });

  it('CA-14 · sin respuesta, `visto` se queda en la hora más alta', async () => {
    await desdeElLunes();
    await intentar(LUNES + 5 * HORA, 'sin_conexion');
    await intentar(LUNES + 2 * HORA, 'sin_conexion');
    await intentar(LUNES - DIA, 'sin_conexion');
    expect(conexion()).toEqual({ lista: LUNES, contacto: LUNES, visto: LUNES + 5 * HORA });
    expect(conexionGuardada()).toMatchObject([{ visto: LUNES + 5 * HORA }]);
    await intentar(LUNES + 6 * HORA, 'sin_conexion');
    expect(conexion()!.visto).toBe(LUNES + 6 * HORA);
  });

  it.each<[string, Respuesta | undefined, number]>([
    ['bien', undefined, LUNES - DIA],
    ['con 503', NO_DISPONIBLE, LUNES],
  ])('CA-14 · con respuesta (%s), un reloj que estaba adelantado vuelve a empezar', async (_, respuesta, lista) => {
    await desdeElLunes();
    await intentar(LUNES + 5 * HORA, 'sin_conexion');
    const ahora = LUNES - DIA;
    await intentar(ahora, respuesta);
    expect(conexion()).toEqual({ lista, contacto: ahora, visto: ahora });
  });

  it.each<[string, Respuesta]>([
    ['sin respuesta', 'sin_conexion'],
    ['con 503', NO_DISPONIBLE],
  ])('CA-11 · si el primero de todos termina %s, se cuenta desde ahí', async (_, respuesta) => {
    servidor.responder('listar_productos', respuesta);
    await abrirComo();
    const primera = conexion()!;
    expect(primera).toEqual({ lista: null, contacto: primera.contacto, visto: primera.contacto });
    expect(primera.contacto).toBeGreaterThanOrEqual(LUNES);
    expect(primera.contacto).toBeLessThanOrEqual(LUNES + 50);
    // El segundo, sin respuesta, ya no lo mueve.
    await intentar(LUNES + HORA, 'sin_conexion');
    expect(conexion()).toEqual({ ...primera, visto: LUNES + HORA });
  });

  it('CA-12 · si contesta la primera página y la segunda no, hubo contacto pero no lista nueva', async () => {
    await desdeElLunes();
    servidor.porPagina = 2;
    servidor.productos = productos(3).map((p) => ({ ...p, version: p.version + 10 }));
    const ahora = LUNES + 5 * HORA;
    servidor.responder('listar_productos', 'normal', 'sin_conexion');
    await intentar(ahora);
    expect(servidor.desdes()).toHaveLength(4);
    expect(verCatalogo().fallo).toEqual({ estado: 'sin_conexion' });
    expect(conexion()).toEqual({ lista: LUNES, contacto: ahora, visto: ahora });
  });

  it('avisa a quien mira, una vez terminado', async () => {
    await desdeElLunes();
    const vistas: unknown[] = [];
    const dejar = suscribirCatalogo(() => vistas.push(conexion()?.visto));
    await intentar(LUNES + HORA, 'sin_conexion');
    dejar();
    expect(vistas.at(-1)).toBe(LUNES + HORA);
  });
});

describe('en el archivo', () => {
  it('sobrevive a cerrar la app, y abrirla no es contacto', async () => {
    await desdeElLunes();
    await intentar(LUNES + HORA, NO_DISPONIBLE);
    await intentar(LUNES + 2 * HORA, 'sin_conexion');
    const esperada = { lista: LUNES, contacto: LUNES + HORA, visto: LUNES + 2 * HORA };
    expect(conexionGuardada()).toEqual([{ bodega: SESION.bodega.id, ...esperada }]);

    // Se abre 9 horas después; el intento todavía no termina.
    await cerrarApp();
    jest.setSystemTime(LUNES + 11 * HORA);
    servidor.retener('listar_productos');
    await abrirComo();
    expect(verCatalogo().bajando).toBe(true);
    expect(conexion()).toEqual(esperada);
    expect(conexionGuardada()).toEqual([{ bodega: SESION.bodega.id, ...esperada }]);
  });

  it('se escribe por intento y no por página: con respuesta, a lo más al llegar y al terminar', async () => {
    servidor.porPagina = 2;
    servidor.productos = productos(7);
    const escrituras = () =>
      recibido.filter((orden) => /\b(INSERT|UPDATE|REPLACE)\b[^;]*\bconexion\b/i.test(orden)).length;
    await abrirComo();
    expect(servidor.de('listar_productos')).toHaveLength(4);
    const deLaBajada = escrituras();
    expect(deLaBajada).toBeGreaterThanOrEqual(1);
    expect(deLaBajada).toBeLessThanOrEqual(2);
    await intentar(LUNES + HORA, 'sin_conexion');
    expect(escrituras()).toBe(deLaBajada + 1);
    await intentar(LUNES + 2 * HORA, NO_DISPONIBLE);
    expect(escrituras()).toBe(deLaBajada + 2);
  });

  it('si el disco está lleno, vale lo que hay en memoria', async () => {
    await desdeElLunes();
    falla.sinEspacio = true;
    await intentar(LUNES + HORA, NO_DISPONIBLE);
    await intentar(LUNES + 3 * HORA, 'sin_conexion');
    expect(conexion()).toEqual({
      lista: LUNES,
      contacto: LUNES + HORA,
      visto: LUNES + 3 * HORA,
    });
    expect(verCatalogo().productos).toHaveLength(3);
    // Al hacer lugar se vuelve a guardar.
    falla.sinEspacio = false;
    await intentar(LUNES + 4 * HORA, 'sin_conexion');
    expect(conexionGuardada()).toMatchObject([{ contacto: LUNES + HORA, visto: LUNES + 4 * HORA }]);
  });

  it('CA-23 · solo guarda la bodega y tres horas', async () => {
    await desdeElLunes();
    await intentar(LUNES + HORA, 'sin_conexion');
    const [fila] = conexionGuardada();
    expect(fila).toStrictEqual({
      bodega: SESION.bodega.id,
      lista: LUNES,
      contacto: LUNES,
      visto: LUNES + HORA,
    });
  });
});

describe('se va con el catálogo', () => {
  /** El lunes, y dos días sin internet. */
  async function dosDiasSinInternet() {
    await desdeElLunes();
    await intentar(LUNES + 2 * DIA, 'sin_conexion');
    expect(conexion()).toMatchObject({ contacto: LUNES });
  }

  it('al salir; al volver a entrar se cuenta de nuevo', async () => {
    await dosDiasSinInternet();
    await salirDeLaCuenta();
    expect(conexion()).toBeNull();
    expect(conexionGuardada()).toEqual([]);
    servidor.responder('listar_productos', 'sin_conexion');
    await abrirComo();
    expect(conexion()).toMatchObject({ lista: null });
    expect(conexion()!.contacto).toBeGreaterThanOrEqual(LUNES + 2 * DIA);
  });

  it('con `sesion_cerrada`', async () => {
    await dosDiasSinInternet();
    await intentar(
      LUNES + 2 * DIA + HORA,
      error(401, 'sesion_cerrada', MENSAJE.sesionCerrada),
    );
    await correr();
    expect(conexion()).toBeNull();
    expect(conexionGuardada()).toEqual([]);
  });

  it('al entrar otra bodega: no hereda ni la fecha de la lista ni la cuenta', async () => {
    await dosDiasSinInternet();
    servidor.responder('listar_productos', 'sin_conexion');
    await reabrir(AJENA);
    expect(conexion()).toMatchObject({ lista: null });
    expect(conexion()!.contacto).toBeGreaterThanOrEqual(LUNES + 2 * DIA);
    expect(conexionGuardada()).toMatchObject([{ bodega: AJENA.bodega.id, lista: null }]);
  });

  it('si el archivo se daña, se cuenta desde ahora', async () => {
    await dosDiasSinInternet();
    await cerrarApp();
    ensuciarArchivo();
    servidor.responder('listar_productos', 'sin_conexion');
    await abrirComo();
    expect(verCatalogo().perdido).toBe(true);
    expect(conexion()).toMatchObject({ lista: null });
    expect(conexion()!.contacto).toBeGreaterThanOrEqual(LUNES + 2 * DIA);
  });
});

it('CA-23 · el `catalogo.db` de la 006 se abre igual, sin bajar todo otra vez, y se cuenta desde ahora', async () => {
  escribirCatalogoAnterior(productos(3));
  servidor.otroCelular(unProducto(4));
  servidor.responder('listar_productos', 'sin_conexion');
  await abrirComo();
  expect(verCatalogo()).toMatchObject({ completo: true, perdido: false });
  expect(enMemoria()).toStrictEqual(productos(3));
  expect(servidor.desdes()).toEqual([3]);
  const { contacto } = conexion()!;
  expect(contacto).toBeGreaterThanOrEqual(LUNES);
  expect(contacto).toBeLessThanOrEqual(LUNES + 50);
  expect(conexion()).toEqual({ lista: null, contacto, visto: contacto });
  expect(conexionGuardada()).toEqual([
    { bodega: SESION.bodega.id, lista: null, contacto, visto: contacto },
  ]);
});
