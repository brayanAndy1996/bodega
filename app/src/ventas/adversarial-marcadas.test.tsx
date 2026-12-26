// Ataques a «Ventas por revisar» y sus avisos (spec 014, A1). Que el dueño dé por revisada una que no
// vio, o que un aviso falte o mienta.
import { router } from 'expo-router';
import { act } from 'expo-router/testing-library';

import {
  avanzar,
  guardarSesion,
  llenarIngreso,
  prepararCelular,
  type Puesta,
  tocable,
  volverDelFondo,
} from '../acceso/tests/apoyo';
import { EL_23, SOLO_DEL_SERVIDOR } from '../acceso/tests/celulares';
import { cerrarApp } from '../productos/tests/catalogo';
import { verMarcadas } from './marcadas';
import { alFondo, toqueSeco } from './tests/anular';
import { idDeVenta } from './tests/archivos';
import { yaVendida } from './tests/hechas';
import {
  comoLlega,
  lasDelDibujo,
  muchasMarcadas,
  tarjetas,
  TEXTO_014 as T,
  unaMarcada,
} from './tests/marcadas';
import { arrancar, boton, botones, leido, pulsar, seLee } from './tests/pantallas';
import { CO_01_COMPLETO, irA, TIENDA_POR_KILO } from './tests/ventas';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  jest.useFakeTimers();
  irA(EL_23);
  servidor = prepararCelular();
  servidor.productos = TIENDA_POR_KILO;
  guardarSesion();
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const abrir = async (ruta = '/marcadas') => {
  const app = await arrancar(EL_23, ruta);
  await avanzar(500);
  return app;
};
const YA_REVISE = /^Ya (la revisé|revisé las)/;
/** Llega otra mientras el dueño tiene la lista a la vista. */
const llegaOtra = () => {
  servidor.marcadas = [...servidor.marcadas, unaMarcada(9, { total: 990 })];
};

// ---------------------------------------------------------------- hallazgos

it('la lista cambia justo cuando el dedo baja sobre «Ya revisé las 3»: la que no vio sigue nueva', async () => {
  lasDelDibujo(servidor);
  await abrir();
  await seLee(T.yaRevise(3));
  llegaOtra();
  // Vuelve a la app: la lista se pide otra vez, y tarda.
  const soltar = servidor.retener('ver_ventas_marcadas');
  await volverDelFondo(70);
  await seLee(T.yaRevise(3));
  const elBoton = await boton(YA_REVISE);
  soltar('normal');
  await avanzar(1);
  await toqueSeco(elBoton);
  await avanzar(1000);
  expect(servidor.revisadasHasta).toBeLessThan(9);
});

it('tras un fallo llega otra: el aviso nombra el botón que hay', async () => {
  lasDelDibujo(servidor);
  await abrir();
  servidor.responder('revisar_ventas_marcadas', 'sin_conexion');
  await pulsar(YA_REVISE);
  await seLee(T.sinRespuesta);
  llegaOtra();
  await volverDelFondo(70);
  await seLee('S/ 9.90', T.yaRevise(4));
  expect(leido()).not.toContain('Toca «Ya revisé las 3»');
});

it('«Inicio» se abre sin señal y la señal vuelve: el aviso sale sin cambiar de pantalla', async () => {
  lasDelDibujo(servidor);
  servidor.cortado = true;
  await abrir('/inicio');
  servidor.cortado = false;
  await avanzar(5 * 60_000);
  expect(leido()).toContain(T.porRevisar(3));
});

// ---------------------------------------------------------------- lo que aguantó

const UNA = comoLlega(unaMarcada(1));
const pagina = (cambios: object): Puesta => ({
  status: 200,
  cuerpo: { ventas: [UNA], nuevas: 1, hasta: 1, hay_mas: false, ...cambios },
});
it.each<[string, Puesta]>([
  ['vacía', { status: 200, cuerpo: {} }],
  ['una página web', { status: 200, texto: '<html>Paga tu wifi</html>' }],
  ['sin `hasta`', pagina({ hasta: undefined })],
  ['con las ventas en `null`', pagina({ ventas: null })],
  ['con un motivo a medias', pagina({ ventas: [{ ...UNA, motivos: [{ motivo: 'precio_distinto' }] }] })],
])('una respuesta %s no es «no hay ninguna», y no deja revisar', async (_, respuesta) => {
  servidor.responder('ver_ventas_marcadas', respuesta, respuesta);
  await abrir();
  await seLee(T.paraVer);
  expect(leido()).not.toContain(T.ninguna);
  expect(botones(YA_REVISE)).toEqual([]);
});

it('el dueño sale con su lista en camino y entra un vendedor: no ve ningún aviso', async () => {
  lasDelDibujo(servidor);
  await abrir('/inicio');
  await seLee(T.porRevisar(3));
  await act(() => router.push('/ajustes'));
  const soltar = servidor.retener('ver_ventas_marcadas');
  await volverDelFondo(70);
  await act(() => router.push('/ventas'));
  await avanzar(300);
  expect(servidor.de('ver_ventas_marcadas')).toHaveLength(2);
  await act(() => router.push('/ajustes'));
  await avanzar(300);
  await pulsar('Salir');
  await avanzar(1000);
  servidor.esVendedor = true;
  await pulsar('Ya tengo cuenta');
  await llenarIngreso();
  await pulsar('Ingresar');
  await tocable('Ajustes');
  soltar(pagina({ nuevas: 3 }));
  await avanzar(1000);
  expect(leido()).not.toContain('por revisar');
  expect(verMarcadas().ventas).toEqual([]);
});

it('cierran la sesión con «Guardando…» a la vista y el servidor sin contestar: va a «Ingreso»', async () => {
  lasDelDibujo(servidor);
  const app = await abrir();
  servidor.responder('revisar_ventas_marcadas', 'colgado');
  await pulsar(YA_REVISE);
  await seLee(T.guardando);
  servidor.cerrarEste(SOLO_DEL_SERVIDOR);
  await avanzar(60_000);
  expect(app.getPathname()).toBe('/ingreso');
  await seLee(SOLO_DEL_SERVIDOR);
  expect(servidor.revisadasHasta).toBe(1);
});

it('anula una de la tercera página: al volver siguen las 45, cada una una vez, y esa, anulada', async () => {
  servidor.marcadas = muchasMarcadas(45);
  yaVendida(servidor, 2, 1700, CO_01_COMPLETO, { hora: EL_23 - 60_000 });
  await abrir();
  await alFondo();
  await alFondo();
  await act(() => router.push(`/ventas/${idDeVenta(2)}`));
  await avanzar(500);
  await pulsar('Anular venta');
  await avanzar(700);
  await pulsar('Sí, anular');
  await avanzar(500);
  await pulsar('Volver');
  await avanzar(500);
  const { ventas, nuevas } = verMarcadas();
  expect(ventas.map((v) => v.venta.id)).toEqual(
    Array.from({ length: 45 }, (_, i) => idDeVenta(45 - i)),
  );
  expect(ventas.filter((v) => v.venta.anulada).map((v) => v.venta.id)).toEqual([idDeVenta(2)]);
  expect(nuevas).toBe(45);
  expect(tarjetas().length).toBeGreaterThan(0);
});
