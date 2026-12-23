// Escenarios de la spec 007 con la app a la vista: cada uno junta varios criterios, como en un día
// real.
import type { Producto } from '@mi-bodega/cliente';
import { act, renderRouter, screen } from 'expo-router/testing-library';
import { Linking } from 'react-native';

import { olvidarSesion } from '../acceso/sesion';
import {
  almacen,
  avanzar,
  BODEGA,
  cambiarEstado,
  OTRO_TOKEN,
  prepararCelular,
  TOKEN,
  tocar,
} from '../acceso/tests/apoyo';
import { verCatalogo } from '../productos/catalogo';
import { cerrarApp } from '../productos/tests/catalogo';
import { unProducto } from '../productos/tests/datos';
import { useCatalogo } from '../productos/useCatalogo';
import { camara } from '../tests/expo-camera';
import { falla } from '../tests/expo-sqlite';
import {
  abrirInicio,
  agregar as tarjetaDe,
  arrancar,
  botones,
  cerrar,
  elegir,
  irACobrar,
  leido,
  propio,
  pulsar,
  seLee,
  venta,
  YAPE_PLIN,
} from './tests/pantallas';
import { confirmada, efectivo, irA, laVenta, llenar, sueltas, YAPE } from './tests/ventas';
import { enviarConPlazo } from './useVentas';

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

const FOSFORO = propio(501, 'Fósforo inventado', { precio: 35, stock: 80, contado: true });
const JABON = propio(502, 'Jabón inventado', { precio: 420, stock: 30, contado: true });
const ATUN = propio(503, 'Atún inventado', { precio: 680, stock: 25, contado: true });

let servidor: ReturnType<typeof prepararCelular>;
/** Lo que demora cada pedido en ir y en volver; una venta puede llegar antes y contestar después. */
const red = { ida: 0, vuelta: 0, ventaAntes: 0, ventaDespues: 0 };

beforeEach(() => {
  jest.useFakeTimers();
  servidor = prepararCelular();
  red.ida = 0;
  red.vuelta = 0;
  red.ventaAntes = 0;
  red.ventaDespues = 0;
  const directo = globalThis.fetch;
  const esperar = (ms: number) =>
    ms ? new Promise<void>((listo) => setTimeout(listo, ms)) : Promise.resolve();
  globalThis.fetch = (async (entrada: RequestInfo | URL, opciones?: RequestInit) => {
    const esVenta = (entrada instanceof Request ? entrada.url : String(entrada)).includes('/ventas/');
    await esperar(red.ida - (esVenta ? red.ventaAntes : 0));
    const respuesta = await directo(entrada, opciones);
    await esperar(red.vuelta + (esVenta ? red.ventaDespues : 0));
    if (servidor.cortado) throw new TypeError('Network request failed');
    return respuesta;
  });
});
afterEach(() => {
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

/** Pasa un intento de bajada, de los que hay cada 30 segundos. */
const otroIntento = () => avanzar(31 * SEGUNDO);
const noSeLee = (...trozos: string[]) =>
  expect(trozos.filter((trozo) => leido().includes(trozo))).toEqual([]);

async function vender(pago: Parameters<typeof confirmada>[1], ...que: [Producto, number][]) {
  await llenar(laVenta(), ...que);
  const id = await confirmada(laVenta(), pago);
  await avanzar(200);
  return id;
}

// ---------------------------------------------------------------------------------------------- 4

/**
 * Se va la señal, vende 90 veces, sale de la cuenta a medio enviar y vuelve a entrar con una red
 * lenta. La bodega tiene 230 productos: la lista llega en dos páginas (CA-19 y CA-24).
 */
it('sale de la cuenta con 90 ventas por enviar y vuelve a entrar con una red lenta', async () => {
  const LINDO = unProducto(1, { nombre: 'Galleta inventada', precio: 80, stock: 500, contado: true });
  const ULTIMO = unProducto(230, { nombre: 'Yogur inventado', precio: 390, stock: 60, contado: true });
  const lista = Array.from({ length: 228 }, (_, i) => unProducto(i + 2));
  servidor.productos = [LINDO, ...lista, ULTIMO];
  /** Lo que de verdad queda en el estante. */
  let hay = 500;
  let saltos: number[] = [];
  /** Las veces que se restó dos veces una venta que el servidor ya tiene y el celular no lo sabe. */
  const dobles: { t: number; stock: number; hay: number; enDuda: number }[] = [];
  let salioLaLista: number | null = null;
  let vistos: Producto[] = [];
  function Pantalla() {
    vistos = useCatalogo().catalogo.productos;
    const stock = vistos.find((p) => p.id === LINDO.id)?.stock;
    // Restar dos veces una venta deja menos de lo que hay.
    if (vistos.length === 230) salioLaLista ??= Date.now();
    if (stock !== undefined && stock < hay) {
      const alla = new Set(servidor.ventas().map((v) => v.id));
      const enDuda = venta().porEnviar.filter((v) => alla.has(v.id)).length;
      // CA-24: solo esa, y ni una más.
      if (stock < hay - enDuda) saltos.push(stock);
      else dobles.push({ t: Date.now() - (salioLaLista ?? 0), stock, hay, enDuda });
    }
    return null;
  }
  const entrar = async (token: string) => {
    almacen.set('sesion', JSON.stringify({ token, bodega: BODEGA }));
    await renderRouter({ index: Pantalla });
  };
  irA(Date.parse('2026-08-15T17:00:00Z'));
  await entrar(TOKEN);
  await avanzar(500);
  servidor.cortado = true;
  for (let i = 0; i < 90; i += 1) {
    hay -= 1;
    await vender(YAPE, [LINDO, 1]);
  }
  saltos = [];
  expect(dobles).toEqual([]);
  salioLaLista = null;
  expect(vistos.find((p) => p.id === LINDO.id)!.stock).toBe(410);

  // Vuelve la señal, lenta. «Salir» no espera más de 3 segundos.
  red.ida = 110;
  red.vuelta = 140;
  red.ventaAntes = 100;
  red.ventaDespues = 150;
  servidor.cortado = false;
  const toco = Date.now();
  let termino = 0;
  void enviarConPlazo().then(() => {
    termino = Date.now();
  });
  await avanzar(3100);
  expect(termino - toco).toBeGreaterThan(0);
  expect(termino - toco).toBeLessThanOrEqual(3000);
  expect(venta().porEnviar.length).toBeGreaterThan(60);
  // Sale sin ninguna respuesta en camino: si el servidor tuviera una venta que el celular no sabe,
  // nadie podría evitar que se restara dos veces por un momento.
  red.vuelta = 0;
  red.ventaDespues = 0;
  await avanzar(350);
  servidor.cortado = true;
  await avanzar(300);
  let salio = '';
  await act(() => void olvidarSesion(TOKEN).then((r) => (salio = r)));
  await avanzar(200);
  expect(salio).toBe('borrada');
  await screen.unmount();
  await cerrarApp();
  vistos = [];

  // Entra otra vez: los 230 productos y vender, sin esperar a la cola.
  red.vuelta = 140;
  red.ventaDespues = 150;
  servidor.cortado = false;
  expect(dobles).toEqual([]);
  salioLaLista = null;
  await entrar(OTRO_TOKEN);
  for (let i = 0; i < 80 && vistos.length < 230; i += 1) await avanzar(25);
  expect(vistos).toHaveLength(230);
  expect(venta().porEnviar.length).toBeGreaterThan(60);
  hay -= 1;
  await llenar(laVenta(), [LINDO, 1], [ULTIMO, 1]);
  const nueva = await confirmada(laVenta(), efectivo(500));
  for (let i = 0; i < 120; i += 1) await avanzar(100);
  expect(venta().porEnviar.length).toBeGreaterThan(20);
  for (let i = 0; i < 1000 && venta().porEnviar.length > 0; i += 1) await avanzar(100);
  await otroIntento();

  expect(saltos).toEqual([]);
  // Como mucho una, y solo hasta que contesta el envío que iba con la primera lista (400 ms).
  expect(dobles.filter((d) => d.enDuda !== 1 || d.stock !== d.hay - 1)).toEqual([]);
  expect(dobles.filter((d) => d.t > 400)).toEqual([]);
  expect(venta()).toMatchObject({ porEnviar: [], noAceptadas: [] });
  expect(servidor.ventas()).toHaveLength(91);
  // 90 × 0.80 + 4.70.
  expect(servidor.ventas().reduce((s, v) => s + v.total, 0)).toBe(7670);
  expect(servidor.ventas().at(-1)!.id).toBe(nueva);
  expect([LINDO, ULTIMO].map((p) => servidor.producto(p.id).stock)).toEqual([409, 59]);
  expect([LINDO, ULTIMO].map((p) => vistos.find((v) => v.id === p.id)!.stock)).toEqual([409, 59]);
  await cerrar();
}, 30_000);

// ---------------------------------------------------------------------------------------------- 5

/**
 * El dinero de un día, en «Inicio» y en «Ventas por enviar»: una venta no aceptada que se anota
 * aparte, otra que se prueba sin señal y después con ella, y dos que solo esperan (CA-1, CA-2, CA-5
 * a CA-8).
 *
 * - 1 jabón y 1 fósforo en efectivo: 4.55, se cobra S/ 4.50. No entra, y se anota.
 * - 2 jabones con Yape: S/ 8.40. No entra; al final sí.
 * - 1 atún con Yape: S/ 6.80. 3 fósforos en efectivo: 1.05, se cobra S/ 1.00.
 */
it('el dinero de un día: una que se anota aparte, otra que se prueba y dos que esperan', async () => {
  const tarde = Date.parse('2026-10-17T22:05:00Z');
  await abrirInicio(servidor, [FOSFORO, JABON, ATUN], tarde);
  servidor.productos = [FOSFORO, ATUN];
  const anotada = await vender(efectivo(500), [JABON, 1], [FOSFORO, 1]);
  await seLee('1 venta de S/ 4.50 no entró a tus cuentas. Toca para verla.');
  noSeLee('enviar');
  await pulsar(/no entró a tus cuentas/);
  await seLee('Anótala en tu cuaderno.', 'hoy, 5:05 p. m. · 2 productos', 'S/ 4.50 · Efectivo');
  await seLee('1 × Jabón inventado', 'S/ 4.20', '1 × Fósforo inventado', 'S/ 0.35');

  // Se arrepiente, después el celular no puede guardarlo, y a la tercera queda.
  await pulsar('Ya la anoté');
  await seLee('¿Ya está en tu cuaderno?');
  await pulsar('No');
  await seLee('1 venta de S/ 4.50 no entró a tus cuentas');
  noSeLee('Anotadas aparte');
  await pulsar('Ya la anoté');
  falla.sinEspacio = true;
  await pulsar('Sí, ya la anoté');
  await seLee('Tu celular no pudo guardarlo. Toca otra vez.', '1 venta de S/ 4.50 no entró');
  falla.sinEspacio = false;
  await pulsar('Sí, ya la anoté');
  await seLee('Anotadas aparte', '1 venta · S/ 4.50');
  noSeLee('no entró a tus cuentas');
  await pulsar('Volver');
  noSeLee('no entró', 'no entraron');

  // La segunda no entra: el monto es solo el de ella.
  const repetida = await vender(YAPE, [JABON, 2]);
  await seLee('1 venta de S/ 8.40 no entró a tus cuentas. Toca para verla.');
  servidor.cortado = true;
  await vender(YAPE, [ATUN, 1]);
  await vender(efectivo(100), [FOSFORO, 3]);
  await otroIntento();
  await seLee('Faltan enviar 2 ventas', '1 venta de S/ 8.40 no entró a tus cuentas.');
  await pulsar(/Faltan enviar 2 ventas/);
  await seLee('Faltan enviar 2 ventas', 'S/ 7.80', 'S/ 6.80 · Yape / Plin', 'S/ 1.00 · Efectivo', '1 venta · S/ 4.50');
  await seLee('No borres la app ni sus datos: estas ventas se perderían.');
  expect(leido().indexOf('S/ 6.80 ·')).toBeLessThan(leido().indexOf('S/ 1.00 ·'));

  // Probar sin señal: ya no es dinero que no entró, sino una que falta enviar.
  await pulsar('Probar otra vez');
  await avanzar(SEGUNDO);
  await seLee('Faltan enviar 3 ventas', 'S/ 16.20', '1 venta · S/ 4.50');
  noSeLee('S/ 8.40 no entró');
  await cerrar();
  await arrancar(tarde + 26 * HORA);
  await otroIntento();
  await seLee('Faltan enviar 3 ventas');
  noSeLee('no entró', 'no entraron');

  // Con señal, el jabón sigue sin estar: esa vuelve, y las otras dos entran.
  servidor.cortado = false;
  await otroIntento();
  await seLee('1 venta de S/ 8.40 no entró a tus cuentas.');
  noSeLee('enviar');
  expect(servidor.ventas().map((v) => v.total)).toEqual([680, 100]);
  await pulsar(/no entró a tus cuentas/);
  await seLee('ayer, 5:05 p. m. · 1 producto', 'S/ 8.40 · Yape / Plin');
  await pulsar('Probar otra vez');
  await seLee('Tampoco entró esta vez.', '1 venta de S/ 8.40 no entró');
  servidor.productos = [...servidor.productos, { ...JABON, version: 900 }];
  await pulsar('Probar otra vez');
  await avanzar(SEGUNDO);
  noSeLee('S/ 8.40', 'Tampoco entró', 'Faltan enviar', 'Falta enviar');
  await seLee('Anotadas aparte', '1 venta · S/ 4.50');
  await pulsar('Volver');
  noSeLee('no entró', 'enviar');

  expect(servidor.ventas().map((v) => v.total)).toEqual([680, 100, 840]);
  expect(servidor.ventas().at(-1)!.id).toBe(repetida);
  expect(servidor.enviadas().filter((id) => id === anotada)).toHaveLength(1);
  expect(servidor.producto(JABON.id).stock).toBe(28);
  await cerrar();
}, 30_000);

// ---------------------------------------------------------------------------------------------- 6

const CONECTATE = 'Conéctate para seguir vendiendo';
const LA_HORA = 'La hora de tu celular cambió';

/**
 * Tres días sin señal que terminan en Año Nuevo, a las 10:30 a. m.: el aviso cambia de «mañana» a
 * «hoy», una venta a medias se termina, se atrasa la hora ya bloqueado, y al volver la señal se
 * sale solo. Después de 6 días cerrada y con señal lenta, el bloqueo no se ve (CA-9 a CA-15).
 */
it('tres días sin señal que terminan en Año Nuevo', async () => {
  const martes = Date.parse('2026-12-29T15:30:00Z');
  await abrirInicio(servidor, [FOSFORO, JABON, ATUN], martes);
  servidor.cortado = true;
  await vender(YAPE, [ATUN, 1]);

  irA(martes + 47 * HORA + 58 * MINUTO);
  await otroIntento();
  await seLee('Falta enviar 1 venta');
  noSeLee('Llevas');
  const aviso = (dia: string) =>
    `Llevas 2 días sin internet. Tienes hasta ${dia}, 10:30 a. m., para conectarte.`;
  irA(martes + 48 * HORA + 2 * MINUTO);
  await otroIntento();
  await seLee(aviso('mañana'));
  irA(Date.parse('2027-01-01T04:50:00Z'));
  await otroIntento();
  await seLee(aviso('mañana'));
  irA(Date.parse('2027-01-01T05:03:00Z'));
  await otroIntento();
  await seLee(aviso('hoy'));
  await pulsar(tarjetaDe(FOSFORO.nombre));
  await irACobrar();
  await elegir(YAPE_PLIN);
  await pulsar('Confirmar venta');
  await avanzar(3500);
  await seLee('Guardada en tu celular. Tienes hasta hoy, 10:30 a. m., para conectarte.');
  await pulsar('Volver al inicio');

  // A las 10:20 empieza una venta; a las 10:32 la termina.
  irA(Date.parse('2027-01-01T15:20:00Z'));
  await otroIntento();
  await pulsar(tarjetaDe(JABON.nombre));
  irA(Date.parse('2027-01-01T15:32:00Z'));
  await otroIntento();
  await seLee('Termina esta venta. Para empezar otra, conéctate a internet.');
  noSeLee(CONECTATE);
  await pulsar(tarjetaDe(JABON.nombre));
  await irACobrar();
  await elegir(YAPE_PLIN);
  await pulsar('Confirmar venta');
  await seLee('Venta registrada', 'S/ 8.40');
  await pulsar('Volver al inicio');
  await seLee(
    CONECTATE,
    'Llevas 3 días sin internet. Tus ventas están guardadas en tu celular.',
    'Según tu celular, hoy es 1 de enero de 2027, 10:3',
    'Faltan enviar 3 ventas',
  );
  expect(botones(tarjetaDe(JABON.nombre))).toEqual([]);

  // La hora se atrasa un día fuera de la app, y luego se arregla.
  const fecha = jest.spyOn(Linking, 'sendIntent').mockResolvedValue(undefined);
  await cambiarEstado('background');
  irA(Date.now() - 24 * HORA);
  await cambiarEstado('active');
  await avanzar(SEGUNDO);
  await seLee(LA_HORA, 'hoy es 31 de diciembre de 2026', 'Faltan enviar 3 ventas');
  noSeLee(CONECTATE);
  await pulsar('Arreglar la hora');
  expect(fecha).toHaveBeenCalledWith('android.settings.DATE_SETTINGS');
  await cambiarEstado('background');
  irA(Date.now() + 24 * HORA);
  await cambiarEstado('active');
  await avanzar(SEGUNDO);
  await seLee(CONECTATE);
  noSeLee(LA_HORA);

  // En «Escanear», lo mismo, con la cámara apagada.
  await tocar('Escanear');
  await avanzar(500);
  await seLee(CONECTATE);
  expect(camara.actual).toBeNull();
  await pulsar('Probar de nuevo');
  await avanzar(SEGUNDO);
  await seLee('Todavía no hay conexión. Prende los datos o acércate a un wifi.');

  // Vuelve la señal, lenta: se quita sola en 30 segundos, y se vende.
  red.ida = 200;
  red.vuelta = 300;
  servidor.cortado = false;
  await otroIntento();
  noSeLee(CONECTATE, LA_HORA);
  expect(camara.actual).not.toBeNull();
  await avanzar(5 * SEGUNDO);
  expect(servidor.ventas().map((v) => v.total).sort((a, b) => a - b)).toEqual([35, 680, 840]);
  await cerrar();

  // Seis días cerrada, y tarda 5 segundos en contestar.
  red.ida = 2500;
  red.vuelta = 2500;
  await arrancar(Date.parse('2027-01-07T15:00:00Z'));
  for (let i = 0; i < 60; i += 1) {
    noSeLee(CONECTATE, LA_HORA, 'Termina esta venta', 'Llevas');
    await avanzar(100);
  }
  expect(verCatalogo().fallo).toBeNull();
  await pulsar(tarjetaDe(ATUN.nombre));
  expect(sueltas(venta().lineas).map((l) => l.cantidad)).toEqual([1]);
  await cerrar();
}, 30_000);
