// Escenarios de la spec 007 sin pantallas: la app como un proceso que puede morir, con el catálogo y
// las ventas juntos y una red que demora. Cada uno junta varios criterios, como en un día real.
import type { Producto, SesionAbierta } from '@mi-bodega/cliente';
import { DatabaseSync } from 'node:sqlite';

import {
  almacen,
  almacenSeguro,
  avanzar,
  cripto,
  error,
  expuestoEnAlgunLado,
  MENSAJE,
  olvidarElProceso,
  OTRO_TOKEN,
  prepararCelular,
  TOKEN,
  uuid,
} from '../acceso/tests/apoyo';
import { correr, escribirCatalogoAnterior, SESION } from '../productos/tests/catalogo';
import { unProducto } from '../productos/tests/datos';
import { falla, otroProceso } from '../tests/expo-sqlite';
import { rutaDeVentas, terminar } from './tests/ventas';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

const SEGUNDO = 1000;
const MINUTO = 60 * SEGUNDO;
const HORA = 60 * MINUTO;

const contado = (n: number, nombre: string, precio: number, stock: number) =>
  unProducto(n, { nombre, precio, stock, contado: true });
const AGUA = contado(301, 'Agua inventada 625 ml', 250, 400);
const ARROZ = contado(302, 'Arroz inventado 1 kg', 560, 90);
const TOFFEE = contado(303, 'Toffee inventado', 37, 300);
const VELITA = contado(304, 'Velita inventada', 237, 40);

type Servidor = ReturnType<typeof prepararCelular>;
type Ventas = typeof import('./ventas');
type Catalogo = typeof import('../productos/catalogo');
type Pago = Parameters<Ventas['confirmar']>[0];
type App = { ventas: Ventas; catalogo: Catalogo; morir: () => void };

const YAPE: Pago = { medio: 'yape_plin' };
const TARJETA: Pago = { medio: 'tarjeta' };
const efectivo = (paga_con: number): Pago => ({ medio: 'efectivo', paga_con });

let servidor: Servidor;
let app: App;
/** Lo que demora cada pedido en ir y en volver. Si la red se corta a la vuelta, no llega. */
const red = { ida: 0, vuelta: 0 };

function ponerDemora() {
  const directo = globalThis.fetch;
  const esperar = (ms: number) =>
    ms ? new Promise<void>((listo) => setTimeout(listo, ms)) : Promise.resolve();
  globalThis.fetch = (async (entrada: RequestInfo | URL, opciones?: RequestInit) => {
    await esperar(red.ida);
    const respuesta = await directo(entrada, opciones);
    await esperar(red.vuelta);
    if (servidor.cortado) throw new TypeError('Network request failed');
    return respuesta;
  });
}

/** Lo que no muere con la app. Se carga antes de poner el servidor: Expo trae su propio `fetch`. */
const plataforma: Record<string, unknown> = {
  react: jest.requireActual('react'),
  'react-native': jest.requireActual('react-native'),
  'expo-constants': jest.requireActual('expo-constants'),
  'expo-router': jest.requireActual('expo-router'),
  'expo-secure-store': almacenSeguro,
  'expo-crypto': cripto,
};

/** Enciende la app como lo hacen sus pantallas: las ventas y, detrás de ellas, el catálogo. */
function encender(sesion: SesionAbierta = SESION) {
  almacen.set('sesion', JSON.stringify(sesion));
  const sqlite = otroProceso();
  jest.isolateModules(() => {
    for (const [nombre, suyo] of Object.entries({ ...plataforma, 'expo-sqlite': sqlite.modulo })) {
      jest.doMock(nombre, () => suyo);
    }
    app = {
      ventas: jest.requireActual<Ventas>('./ventas'),
      catalogo: jest.requireActual<Catalogo>('../productos/catalogo'),
      morir() {
        sqlite.morir();
        olvidarElProceso();
      },
    };
  });
  void app.catalogo.abrirCatalogo(sesion, app.ventas.abrirVentas(sesion));
}

/** Se cierra, con lo que estaba guardando ya en el disco, y se vuelve a abrir. */
async function reencender() {
  await correr();
  app.morir();
  falla.tras = null;
  encender();
  await correr();
}

const ver = () => app.ventas.verVentas();
const permiso = () => {
  app.ventas.revisarVenta();
  return ver().permiso;
};
const ponerHora = (hora: number) => jest.setSystemTime(hora);
/** Pasa un intento de bajada, de los que hay cada 30 segundos. */
const otroIntento = () => avanzar(31 * SEGUNDO);
const suma = (totales: number[]) => totales.reduce((a, b) => a + b, 0);

/** Arma la venta y la confirma; da su identificador. */
async function vender(pago: Pago, ...que: [Producto, number][]): Promise<string> {
  for (const [producto, cantidad] of que) {
    for (let i = 0; i < cantidad; i += 1) expect(app.ventas.agregar(producto)).toBe('listo');
  }
  return confirmar(pago);
}

async function confirmar(pago: Pago): Promise<string> {
  const guardada = await terminar(app.ventas.confirmar(pago));
  if (typeof guardada !== 'object') throw new Error(`Confirmar dio «${guardada}»`);
  return guardada.id;
}

/** Los cuerpos distintos con que se envió esa venta, sin contar `reloj`. */
function cuerposDe(id: string): string[] {
  const cuerpos = servidor
    .de('vender')
    .filter((p) => p.ruta.endsWith(id))
    .map((p) => JSON.stringify({ ...p.cuerpo, reloj: null }));
  return [...new Set(cuerpos)];
}
const vecesEnviada = (id: string) => servidor.enviadas().filter((v) => v === id).length;

beforeEach(() => {
  jest.useFakeTimers();
  servidor = prepararCelular();
  servidor.productos = [AGUA, ARROZ, TOFFEE, VELITA];
  red.ida = 0;
  red.vuelta = 0;
  ponerDemora();
});
afterEach(() => {
  app.morir();
  expect(servidor.violaciones).toEqual([]);
  expect(expuestoEnAlgunLado(TOKEN)).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

// ---------------------------------------------------------------------------------------------- 1

/** Siempre los mismos cortes. */
function azar(semilla: number) {
  let s = semilla;
  return (hasta: number) => {
    s = (s * 1103515245 + 12345) % 2147483648;
    return Math.floor((s / 2147483648) * hasta);
  };
}

/**
 * Tres días sin señal y 130 ventas. La señal vuelve de a ratos, con la app cayéndose, una venta que
 * el servidor no acepta y clientes que siguen comprando (CA-6, CA-9, CA-13, CA-18 y CA-19).
 *
 * Por cada 4 ventas: 2 aguas con Yape (S/ 5.00), 1 arroz en efectivo (S/ 5.60), 3 toffees en
 * efectivo (1.11, se cobra S/ 1.10) y 1 agua con 1 toffee en efectivo (2.87, se cobra S/ 2.80).
 * De 130: 33, 33, 32 y 32. Son S/ 474.60, 98 aguas, 33 arroces y 128 toffees.
 */
it('130 ventas sin señal, cortes, algunas que el servidor no acepta y clientes que siguen comprando', async () => {
  const lunes = Date.parse('2026-07-20T13:00:00Z');
  ponerHora(lunes);
  encender();
  await correr();
  servidor.cortado = true;

  const todas: string[] = [];
  for (let i = 0; i < 130; i += 1) {
    ponerHora(lunes + (i + 1) * 19 * MINUTO);
    const tipos: (() => Promise<string>)[] = [
      () => vender(YAPE, [AGUA, 2]),
      () => vender(efectivo(1000), [ARROZ, 1]),
      () => vender(efectivo(200), [TOFFEE, 3]),
      () => vender(efectivo(500), [AGUA, 1], [TOFFEE, 1]),
    ];
    todas.push(await tipos[i % 4]!());
  }
  expect(suma(ver().porEnviar.map((v) => v.total))).toBe(47_460);
  let cobrado = 47_460;

  /** Cada venta está en algún lado, una sola vez en el celular, y no falta ni sobra dinero. */
  const cuadra = () => {
    const alla = new Map(servidor.ventas().map((v) => [v.id, v.total]));
    const aqui = [...ver().porEnviar, ...ver().noAceptadas];
    expect(new Set(aqui.map((v) => v.id)).size).toBe(aqui.length);
    expect(todas.filter((id) => !alla.has(id) && !aqui.some((v) => v.id === id))).toEqual([]);
    const solo = aqui.filter((v) => !alla.has(v.id)).map((v) => v.total);
    expect(suma([...alla.values()]) + suma(solo)).toBe(cobrado);
  };

  ponerHora(lunes + 73 * HORA);
  await otroIntento();
  await reencender();
  expect(permiso()).toEqual({ estado: 'sin_contacto' });
  expect(app.ventas.agregar(AGUA)).toBe('sin_permiso');
  cuadra();

  // Vuelve la señal. La venta 46 que se envía no la acepta.
  servidor.responder(
    'vender',
    ...Array.from({ length: 45 }, () => 'normal' as const),
    error(422, 'venta_invalida', MENSAJE.ventaInvalida),
  );
  red.ida = 80;
  red.vuelta = 120;
  servidor.cortado = false;
  for (let i = 0; i < 310 && permiso().estado !== 'puede'; i += 1) await avanzar(100);
  expect(permiso()).toEqual({ estado: 'puede', hasta: null });
  expect(app.catalogo.verCatalogo().fallo).toBeNull();
  // Se desbloquea con la primera respuesta, no al terminar la cola.
  expect(ver().porEnviar.length).toBeGreaterThan(120);
  await avanzar(2 * SEGUNDO);
  todas.push(await vender(YAPE, [AGUA, 2]));
  cobrado += 500;
  cuadra();

  // Se cae con casi toda la cola y otra vez sin señal: el contacto de recién vale.
  servidor.cortado = true;
  app.morir();
  encender();
  await otroIntento();
  expect(permiso()).toEqual({ estado: 'puede', hasta: null });
  todas.push(await vender(efectivo(1000), [ARROZ, 1]));
  cobrado += 560;
  cuadra();

  const alAzar = azar(20_260_720);
  let reintentada: string | null = null;
  for (let corte = 0; corte < 14; corte += 1) {
    servidor.cortado = false;
    void app.catalogo.actualizarCatalogo();
    await avanzar(600 + alAzar(2400));
    const [mala] = ver().noAceptadas;
    if (mala && !reintentada) {
      expect(mala).toMatchObject({ mensaje: MENSAJE.ventaInvalida, anotada: false });
      reintentada = mala.id;
      // En medio del recorrido, y con dos toques.
      void app.ventas.probarOtraVez(mala.id);
      void app.ventas.probarOtraVez(mala.id);
      await avanzar(alAzar(300));
    }
    if (corte % 3 !== 0) servidor.cortado = true;
    if (corte % 2 === 0) {
      app.morir();
      encender();
    }
    await avanzar(300);
    cuadra();
  }
  expect(reintentada).not.toBeNull();

  servidor.cortado = false;
  for (let i = 0; i < 4; i += 1) await otroIntento();
  expect(ver()).toMatchObject({ porEnviar: [], noAceptadas: [] });
  expect(servidor.ventas().map((v) => v.id).sort()).toEqual([...todas].sort());
  expect(suma(servidor.ventas().map((v) => v.total))).toBe(48_520);
  expect(todas.filter((id) => cuerposDe(id).length !== 1)).toEqual([]);
  // 400 − 100, 90 − 34 y 300 − 128, en el servidor y en el celular.
  const quedan = [AGUA, ARROZ, TOFFEE].map(({ id }) => servidor.producto(id).stock);
  expect(quedan).toEqual([300, 56, 172]);
  const aqui = app.catalogo.verCatalogo().productos;
  expect([AGUA, ARROZ, TOFFEE].map(({ id }) => aqui.find((p) => p.id === id)!.stock)).toEqual(quedan);
  await reencender();
  expect(ver()).toMatchObject({ porEnviar: [], noAceptadas: [] });
}, 40_000);

// ---------------------------------------------------------------------------------------------- 2

/** `ventas.db` como lo dejó la app de la 006. */
function ventasDeLa006(filas: { id: string; datos: object; rechazo: string | null }[]) {
  const base = new DatabaseSync(rutaDeVentas());
  base.exec(`
    CREATE TABLE actual (bodega TEXT PRIMARY KEY, datos TEXT NOT NULL);
    CREATE TABLE ultima (bodega TEXT PRIMARY KEY, datos TEXT NOT NULL);
    CREATE TABLE cola (id TEXT PRIMARY KEY, bodega TEXT NOT NULL, datos TEXT NOT NULL, rechazo TEXT);
  `);
  const poner = base.prepare('INSERT INTO cola VALUES (?, ?, ?, ?)');
  for (const { id, datos, rechazo } of filas) {
    poner.run(id, SESION.bodega.id, JSON.stringify(datos), rechazo);
  }
  base.close();
}

/**
 * Se actualiza sin señal desde la 006, con ventas de hace 5 días. De ahí en adelante, los 3 días y
 * el reloj se cruzan: la hora se adelanta 5 horas y vuelve, con una venta a medias; se atrasa 2
 * días estando ya bloqueada; un wifi que contesta otra cosa; un 503; y un celular un año adelantado
 * que se corrige con internet (CA-9 a CA-12, CA-14, CA-15 y CA-23).
 */
it('desde la 006, con los 3 días y el reloj cruzados', async () => {
  const T0 = Date.parse('2026-09-10T15:20:00Z');
  const vieja = T0 - 120 * HORA;
  const de = (producto: Producto, cantidad: number) => ({
    producto_id: producto.id,
    nombre: producto.nombre,
    precio: producto.precio,
    cantidad,
  });
  escribirCatalogoAnterior([AGUA, ARROZ, TOFFEE, VELITA]);
  ventasDeLa006([
    { id: uuid(41), rechazo: null, datos: { lineas: [de(VELITA, 1)], pago: efectivo(230), total: 230, hora: vieja } },
    { id: uuid(42), rechazo: MENSAJE.ventaInvalida, datos: { lineas: [de(ARROZ, 2)], pago: YAPE, total: 1120, hora: vieja + HORA } },
    { id: uuid(43), rechazo: null, datos: { lineas: [de(AGUA, 4)], pago: TARJETA, total: 1000, hora: vieja + 2 * HORA } },
  ]);
  servidor.cortado = true;
  ponerHora(T0);
  encender();
  await correr();

  // Los 3 días cuentan desde que se abre, y lo que había sigue, con sus montos.
  expect(permiso()).toEqual({ estado: 'puede', hasta: null });
  expect(ver().porEnviar.map((v) => [v.id, v.total, v.pago.medio, v.hora])).toEqual([
    [uuid(41), 230, 'efectivo', vieja],
    [uuid(43), 1000, 'tarjeta', vieja + 2 * HORA],
  ]);
  expect(ver().noAceptadas).toMatchObject([
    { id: uuid(42), total: 1120, hora: vieja + HORA, mensaje: MENSAJE.ventaInvalida, anotada: false },
  ]);

  /** Desde las 48 horas dice hasta cuándo: 72 desde el contacto, con lo que demora abrir. */
  const conLimite = (contacto: number) => {
    const ahora = permiso();
    if (ahora.estado !== 'puede' || ahora.hasta === null) throw new Error(JSON.stringify(ahora));
    expect(ahora.hasta).toBeGreaterThanOrEqual(contacto + 72 * HORA);
    expect(ahora.hasta).toBeLessThan(contacto + 72 * HORA + 40 * SEGUNDO);
  };
  ponerHora(T0 + 48 * HORA - MINUTO);
  await reencender();
  expect(permiso()).toEqual({ estado: 'puede', hasta: null });
  ponerHora(T0 + 48 * HORA + MINUTO);
  conLimite(T0);

  // Se adelanta 5 horas por error y así empieza una venta; luego se pone bien.
  ponerHora(T0 + 55 * HORA);
  await otroIntento();
  expect(app.ventas.agregar(TOFFEE)).toBe('listo');
  const tope = Date.now();
  ponerHora(T0 + 50 * HORA);
  await reencender();
  expect(permiso()).toEqual({ estado: 'reloj' });
  // Es de hace rato: primero se pregunta. Seguir con ella no mira el permiso.
  expect(app.ventas.agregar(TOFFEE)).toBe('olvidada');
  app.ventas.seguirConLaVenta();
  expect(app.ventas.agregar(TOFFEE)).toBe('listo');
  expect(app.ventas.cambiarCantidad(TOFFEE.id, 10)).toBe('listo');
  await confirmar(efectivo(400));
  expect(app.ventas.agregar(TOFFEE)).toBe('sin_permiso');
  // Probar sin señal, muchas veces, no perdona.
  for (let i = 0; i < 4; i += 1) await otroIntento();
  await reencender();
  expect(permiso()).toEqual({ estado: 'reloj' });
  ponerHora(tope - 11 * MINUTO);
  expect(permiso()).toEqual({ estado: 'reloj' });
  ponerHora(tope - 9 * MINUTO);
  conLimite(T0);

  // Al cumplirse los 3 días hay una venta a medias: se termina, y ninguna más empieza.
  ponerHora(T0 + 72 * HORA - MINUTO);
  await otroIntento();
  expect(app.ventas.agregar(AGUA)).toBe('listo');
  ponerHora(T0 + 72 * HORA + MINUTO);
  await otroIntento();
  await reencender();
  expect(permiso()).toEqual({ estado: 'sin_contacto' });
  expect(app.ventas.agregar(ARROZ)).toBe('listo');
  await confirmar(YAPE);
  expect(app.ventas.agregar(AGUA)).toBe('sin_permiso');

  // Atrasar la hora 2 días no sirve, y ponerla bien tampoco devuelve los 3 días.
  ponerHora(T0 + 25 * HORA);
  await otroIntento();
  expect(permiso()).toEqual({ estado: 'reloj' });
  expect(app.ventas.agregar(AGUA)).toBe('sin_permiso');
  ponerHora(T0 + 74 * HORA);
  await otroIntento();
  expect(permiso()).toEqual({ estado: 'sin_contacto' });
  // Con las dos cosas a la vez, manda la que no se arregla poniendo bien la hora.
  ponerHora(T0 + 80 * HORA);
  await otroIntento();
  ponerHora(T0 + 75 * HORA);
  await otroIntento();
  expect(permiso()).toEqual({ estado: 'sin_contacto' });

  // Un wifi con su página: no es contacto. Un servidor que dice que no puede: sí.
  servidor.cortado = false;
  servidor.responder('listar_productos', { status: 200, texto: '<html>Bienvenido</html>' });
  await otroIntento();
  expect(permiso()).toEqual({ estado: 'sin_contacto' });
  const noPuede = error(503, 'no_disponible', MENSAJE.noDisponible);
  servidor.responder('listar_productos', noPuede, noPuede);
  await otroIntento();
  expect(permiso()).toEqual({ estado: 'puede', hasta: null });
  const contacto = Date.now();
  servidor.cortado = true;
  await reencender();
  ponerHora(contacto + 47 * HORA);
  await otroIntento();
  expect(permiso()).toEqual({ estado: 'puede', hasta: null });
  await vender(efectivo(300), [AGUA, 1]);
  // La cola estuvo entera todo este tiempo.
  expect(ver().porEnviar.map((v) => v.total)).toEqual([230, 1000, 370, 810, 250]);
  expect(ver().noAceptadas).toHaveLength(1);

  // Un año adelantado y con señal; se corrige con señal, y después se va: se vende.
  ponerHora(contacto + 365 * 24 * HORA);
  servidor.cortado = false;
  await otroIntento();
  ponerHora(contacto + 50 * HORA);
  await otroIntento();
  servidor.cortado = true;
  await otroIntento();
  await reencender();
  expect(permiso()).toEqual({ estado: 'puede', hasta: null });
  expect(app.ventas.agregar(AGUA)).toBe('listo');

  expect(ver().porEnviar).toEqual([]);
  const entraron = servidor.ventas().map((v) => v.total);
  expect(entraron.sort((a, b) => a - b)).toEqual([230, 250, 370, 810, 1000]);
  expect(vecesEnviada(uuid(42))).toBe(0);
  expect(ver().noAceptadas).toMatchObject([{ id: uuid(42), total: 1120 }]);
}, 30_000);

// ---------------------------------------------------------------------------------------------- 3

/**
 * Dos ventas que el servidor no acepta porque un producto ya no está, y una más sin señal:
 * - `uno`: 2 velitas en efectivo, 4.74, se cobra S/ 4.70.
 * - `dos`: 1 velita y 3 aguas con Yape, S/ 9.87.
 * - `tres`: 1 agua con tarjeta, S/ 2.50, por enviar.
 */
async function conDosNoAceptadas() {
  ponerHora(Date.parse('2026-11-03T21:00:00Z'));
  encender();
  await correr();
  servidor.productos = [AGUA, ARROZ, TOFFEE];
  const uno = await vender(efectivo(500), [VELITA, 2]);
  await avanzar(5 * SEGUNDO);
  const dos = await vender(YAPE, [VELITA, 1], [AGUA, 3]);
  await avanzar(5 * SEGUNDO);
  servidor.cortado = true;
  const tres = await vender(TARJETA, [AGUA, 1]);
  expect(ver().noAceptadas.map((v) => [v.id, v.total])).toEqual([
    [uno, 470],
    [dos, 987],
  ]);
  return { uno, dos, tres };
}

/** Todo lo que el celular sabe de esa venta, esté donde esté, y dónde está. */
function donde(id: string) {
  const { porEnviar, noAceptadas } = ver();
  const datos = [...porEnviar, ...noAceptadas]
    .filter((v) => v.id === id)
    .map(({ lineas, pago, total, hora }) => JSON.stringify({ lineas, pago, total, hora }));
  return {
    datos,
    sitio: porEnviar.some((v) => v.id === id) ? 'por enviar' : 'no aceptada',
    anotada: noAceptadas.find((v) => v.id === id)?.anotada,
  };
}

/** La app muere en cada operación del disco (CA-6, CA-7), y luego la historia completa. */
it('la app muere al probar y al anotar una no aceptada, y luego la historia completa', async () => {
  for (const accion of ['probar', 'anotar'] as const) {
    for (let salen = 0; salen <= 7; salen += 1) {
      app?.morir();
      servidor = prepararCelular();
      servidor.productos = [AGUA, ARROZ, TOFFEE, VELITA];
      ponerDemora();
      const { uno, dos, tres } = await conDosNoAceptadas();
      const antes = [uno, dos, tres].map((id) => donde(id).datos);
      falla.tras = salen;
      let dijo: unknown;
      if (accion === 'probar') await terminar(app.ventas.probarOtraVez(uno));
      else {
        dijo = await terminar(app.ventas.yaLaAnote(uno));
        // Lo que se ve es lo que dijo: si no se guardó, sigue avisando.
        expect([dijo, donde(uno).anotada]).toEqual([dijo, dijo === 'listo']);
      }
      await reencender();
      const caso = `${accion} ${salen}`;
      expect([caso, [uno, dos, tres].map((id) => donde(id).datos)]).toEqual([caso, antes]);
      expect([caso, donde(dos).sitio, donde(tres).sitio]).toEqual([caso, 'no aceptada', 'por enviar']);
      if (dijo === 'listo') expect([caso, donde(uno).anotada]).toEqual([caso, true]);
      if (salen === 7) {
        expect(donde(uno)).toMatchObject(
          accion === 'probar'
            ? { sitio: 'por enviar' }
            : { sitio: 'no aceptada', anotada: true },
        );
      }
    }
  }
  app.morir();
  servidor = prepararCelular();
  servidor.productos = [AGUA, ARROZ, TOFFEE, VELITA];
  ponerDemora();
  const { uno, dos, tres } = await conDosNoAceptadas();
  const deDos = donde(dos).datos;

  // Sin espacio no se anota, y lo dice; con espacio, queda anotada aunque la app se cierre.
  falla.sinEspacio = true;
  expect(await terminar(app.ventas.yaLaAnote(dos))).toBe('fallo');
  expect(donde(dos).anotada).toBe(false);
  falla.sinEspacio = false;
  expect(await terminar(app.ventas.yaLaAnote(dos))).toBe('listo');

  // Sin señal, la otra pasa a las que faltan enviar, en su lugar de antes.
  expect(await terminar(app.ventas.probarOtraVez(uno))).not.toBe('esperando');
  await reencender();
  expect(ver().porEnviar.map((v) => v.id)).toEqual([uno, tres]);
  expect(ver().noAceptadas.map((v) => [v.id, v.total, v.anotada])).toEqual([[dos, 987, true]]);

  // Con señal todavía no la acepta: vuelve, sin anotar. La anotada no se envía sola.
  const enviosDeDos = vecesEnviada(dos);
  servidor.cortado = false;
  await otroIntento();
  expect(ver().porEnviar).toEqual([]);
  expect(ver().noAceptadas.map((v) => [v.id, v.anotada])).toEqual([
    [uno, false],
    [dos, true],
  ]);
  expect(servidor.ventas().map((v) => v.id)).toEqual([tres]);

  // El producto vuelve. Dos toques, y la app muere cuando el servidor ya la guardó.
  servidor.productos = [...servidor.productos, { ...VELITA, version: 400 }];
  red.ida = 60;
  red.vuelta = 900;
  void app.ventas.probarOtraVez(uno);
  void app.ventas.probarOtraVez(uno);
  await avanzar(400);
  expect(servidor.ventas().map((v) => v.id)).toEqual([tres, uno]);
  servidor.cortado = true;
  await reencender();
  // El servidor la tiene: no puede salir como dinero que no entró.
  expect(ver().noAceptadas.map((v) => v.id)).toEqual([dos]);
  expect(ver().porEnviar.map((v) => v.id)).toEqual([uno]);
  servidor.cortado = false;
  await otroIntento();
  await otroIntento();
  expect(ver().porEnviar).toEqual([]);

  // Un día después, saliendo y volviendo a entrar, la anotada sigue ahí y nadie la envió.
  ponerHora(Date.now() + 24 * HORA);
  almacen.delete('sesion');
  await terminar(app.ventas.olvidarVentaActual());
  app.ventas.cerrarVentas();
  await terminar(app.catalogo.borrarCatalogo());
  app.morir();
  encender({ ...SESION, token: OTRO_TOKEN });
  await otroIntento();
  expect(donde(dos)).toEqual({ datos: deDos, sitio: 'no aceptada', anotada: true });
  expect(vecesEnviada(dos)).toBe(enviosDeDos);
  expect(servidor.ventas().map((v) => [v.id, v.total])).toEqual([
    [tres, 250],
    [uno, 470],
  ]);
  expect([uno, tres].map((id) => cuerposDe(id).length)).toEqual([1, 1]);
  expect(servidor.producto(VELITA.id).stock).toBe(38);
  expect(servidor.producto(AGUA.id).stock).toBe(399);
}, 30_000);
