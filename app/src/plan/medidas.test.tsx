// CA-22 (spec 022): que entre en un celular. A 360 × 640 la tarjeta se ve con sus botones sin desplazar, y siguen
// los límites de siempre: tocables de 48, letra de 14 o más, contraste y nada tapado (docs/diseno 02m, 03h, 47 y
// 11h). Las alturas se calculan por lo bajo (`ventas/tests/alturas.ts`).
import { fireEvent } from 'expo-router/testing-library';

import { avanzar, error, MENSAJE, prepararCelular } from '../acceso/tests/apoyo';
import { EN_GRACIA, EN_PRUEBA, RECIEN_BASICO, VENCIDA } from '../acceso/tests/plan';
import { elMartes } from '../acceso/tests/resumen';
import { cumpleLosLimites, tapados } from '../clientes/tests/pantallas-pagos';
import { medidasDeSiempre, medirDe } from '../clientes/tests/pantallas';
import { cerrarApp } from '../productos/tests/catalogo';
import { seEscondeBajoLaBarra } from '../ventas/tests/alturas';
import { boton, HOY, HUEVO, pulsar, seLee } from '../ventas/tests/pantallas';
import { irA, LECHE, TIENDA_POR_KILO } from '../ventas/tests/ventas';
import { abrir, abrirVencida, enterarse, T, UN_AVISO } from './tests/apoyo';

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
  irA(HOY);
  servidor = prepararCelular();
  servidor.resumen = elMartes();
});
afterEach(async () => {
  medidasDeSiempre();
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const LISTA = [...TIENDA_POR_KILO, HUEVO];
const MEDIDAS = [
  [360, 640],
  [390, 844],
] as const;

describe.each(MEDIDAS)('la tarjeta a %i × %i', (ancho, alto) => {
  beforeEach(() => medirDe(ancho, alto));

  it.each(['/inicio', '/escanear'])('en %s, sus dos botones se ven sin desplazar', async (ruta) => {
    await abrirVencida(servidor, ruta, LISTA);
    await seLee(T.titulo, T.dueno);
    expect(seEscondeBajoLaBarra(await boton(T.verMiPlan))).toBe(0);
    expect(seEscondeBajoLaBarra(await boton(T.probar))).toBe(0);
    cumpleLosLimites();
  });

  it('también con el caso más alto: «Todavía no está activo.», y sin internet', async () => {
    await abrirVencida(servidor, '/inicio', LISTA);
    await pulsar(T.probar);
    await seLee(T.todaviaNo);
    expect(seEscondeBajoLaBarra(await boton(T.probar))).toBe(0);
    servidor.cortado = true;
    await enterarse();
    await seLee(T.conectate);
    expect(seEscondeBajoLaBarra(await boton(T.probar))).toBe(0);
    cumpleLosLimites();
  });

  it('a quien no es el dueño', async () => {
    servidor.esVendedor = true;
    await abrirVencida(servidor, '/inicio', LISTA);
    await seLee(T.noEsDueno);
    expect(seEscondeBajoLaBarra(await boton(T.probar))).toBe(0);
    cumpleLosLimites();
  });

  it.each([
    ['la prueba', EN_PRUEBA],
    ['la gracia', EN_GRACIA],
    ['el plan recién cambiado', RECIEN_BASICO],
  ])('el aviso de %s: se toca con el dedo, y la cuadrícula empieza a la vista', async (_, suscripcion) => {
    servidor.suscripcion = suscripcion;
    await abrir(servidor, '/inicio', LISTA);
    expect(seEscondeBajoLaBarra(await boton(UN_AVISO))).toBe(0);
    expect(seEscondeBajoLaBarra(await boton(/^Agregar Huevo/))).toBe(0);
    cumpleLosLimites();
  });

  it.each([
    ['en prueba', EN_PRUEBA],
    ['en «Solo ver»', VENCIDA],
    ['Básico', RECIEN_BASICO],
  ])('«Mi plan» %s: nada tapado ni chico', async (_, suscripcion) => {
    servidor.suscripcion = suscripcion;
    await abrir(servidor, '/mi-plan', LISTA);
    await seLee(T.incluye);
    expect(tapados(await boton(T.escribir))).toEqual([]);
    cumpleLosLimites();
  });

  it('«Mi plan» sin internet, y a quien no es el dueño', async () => {
    servidor.responder('ver_suscripcion', 'sin_conexion', error(403, 'solo_dueno', MENSAJE.soloDueno));
    await abrir(servidor, '/mi-plan', LISTA);
    await seLee(T.paraVer);
    cumpleLosLimites();
    await pulsar(T.probar);
    await seLee(MENSAJE.soloDueno);
    cumpleLosLimites();
  });

  it.each(['/productos', `/producto/${LECHE.id}`, '/producto/nuevo', '/fiados', '/gastos'])(
    'con lo de anotar apagado, %s',
    async (ruta) => {
      await abrirVencida(servidor, ruta, LISTA);
      await seLee(T.noSeAnota);
      cumpleLosLimites();
    },
  );
});

it('dos toques seguidos en «Probar de nuevo» piden una vez', async () => {
  await abrirVencida(servidor, '/inicio', LISTA);
  await seLee(T.titulo);
  const antes = servidor.desdes().length;
  const soltar = servidor.retener('listar_productos');
  const probar = await boton(T.probar);
  await fireEvent.press(probar);
  await fireEvent.press(probar);
  soltar('normal');
  await avanzar(500);
  expect(servidor.desdes().length).toBe(antes + 1);
});
