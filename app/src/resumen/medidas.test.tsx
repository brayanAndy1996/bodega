// CA-22 y los límites de siempre (spec 015; plan.md, «Pantallas»; docs/diseno 16b y 02i): a 360 × 640 se
// ven vendido y sus tres cuadros sin desplazar, y en cada estado nada queda tapado ni cortado, todo lo
// que se toca mide 48 y la letra, 14 o más.
import { prepararCelular, tocable, volverDelFondo, avanzar } from '../acceso/tests/apoyo';
import { conHoy, elMartes } from '../acceso/tests/resumen';
import { cumpleLosLimites } from '../clientes/tests/pantallas-pagos';
import { medidasDeSiempre, medirDe } from '../clientes/tests/pantallas';
import { cerrarApp } from '../productos/tests/catalogo';
import { encima, sinCortar } from '../productos/tests/stock';
import { seEscondeBajoLaBarra } from '../ventas/tests/alturas';
import { dice } from '../ventas/tests/anular';
import { colaDe, escribirVentasDeLa006 } from '../ventas/tests/archivos';
import { HOY, propio } from '../ventas/tests/pantallas';
import { GASEOSA, irA, TIENDA_POR_KILO } from '../ventas/tests/ventas';
import { abrirCon, altoDeSuCaja, barras, conEtiqueta, periodo, TEXTO_015 as T } from './tests/apoyo';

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

const elTexto = (texto: string) => encima().getByText(sinCortar(texto));
const escondidos = (textos: string[]) =>
  textos
    .map((t) => `${t}: ${seEscondeBajoLaBarra(elTexto(t))}`)
    .filter((t) => !t.endsWith(': 0'));

/** Montos de más de diez mil soles: se leen enteros. */
const grandes = () => {
  const resumen = conHoy(
    { vendido: 9999999, efectivo: 8888888, ventas: 9999, fiado: 1234567, de_pagos: 1000000, devuelto: 1200000 },
    7777777,
    1111111,
  );
  return resumen;
};

describe('CA-22 · a 360 × 640, sin desplazar', () => {
  it.each([
    ['el martes', () => elMartes(), ['S/ 57.50', 'ganancia', 'ventas', 'en efectivo']],
    ['una pérdida', () => conHoy({}, -50, 0), ['S/ 57.50', 'pérdida', 'ventas', 'en efectivo']],
    ['ganancia vacía', () => conHoy({}, null), ['S/ 57.50', 'ganancia', 'ventas', 'en efectivo']],
  ])('%s: vendido y sus tres cuadros', async (_, resumen, seVen) => {
    servidor.resumen = resumen();
    medirDe(360, 640);
    await abrirCon(servidor);
    expect(escondidos(seVen)).toEqual([]);
  });

  it('a quien no es el dueño, vendido y sus dos cuadros', async () => {
    servidor.esVendedor = true;
    medirDe(360, 640);
    await abrirCon(servidor);
    expect(escondidos(['S/ 57.50', 'ventas', 'en efectivo'])).toEqual([]);
  });
});

describe('las medidas del dibujo', () => {
  it.each([
    [390, 844, 128],
    [360, 640, 100],
  ])('a %i × %i, «Vendiste» mide %i', async (ancho, alto, mide) => {
    medirDe(ancho, alto);
    await abrirCon(servidor);
    expect(altoDeSuCaja(encima().getByText('Vendiste'))).toBe(mide);
  });

  it('con los dos avisos mide 100, y las barras se ven enteras', async () => {
    const cola = colaDe(2, GASEOSA, HOY - 120_000);
    for (const { id } of cola) servidor.trabadas.add(id);
    escribirVentasDeLa006({ cola });
    medirDe(390, 844);
    await abrirCon(servidor);
    servidor.cortado = true;
    await volverDelFondo(61);
    dice(T.conCifrasSinInternet, T.porEnviar(2));
    expect(altoDeSuCaja(encima().getByText('Vendiste'))).toBe(100);
    barras();
    expect(seEscondeBajoLaBarra(conEtiqueta((e) => e.startsWith('Ventas por día'))[0]!)).toBe(0);
  });
});

describe.each([
  [390, 844],
  [360, 640],
])('los límites a %i × %i', (ancho, alto) => {
  beforeEach(() => medirDe(ancho, alto));

  it.each(['Hoy', '7 días', 'Este mes'] as const)('«Resumen», %s', async (cual) => {
    await abrirCon(servidor);
    await periodo(cual);
    cumpleLosLimites();
  });

  it('«Resumen» con montos grandes', async () => {
    servidor.resumen = grandes();
    await abrirCon(servidor);
    dice('99999.99', '77777.77', '88888.88');
    cumpleLosLimites();
  });

  it('«Resumen» sin internet ni cifras', async () => {
    servidor.resumen = null;
    await abrirCon(servidor);
    await tocable(T.probar);
    cumpleLosLimites();
  });

  it.each([
    ['con cifras', () => elMartes()],
    ['con un monto grande', grandes],
  ])('«Inicio» %s', async (_, resumen) => {
    servidor.resumen = resumen();
    await abrirCon(servidor, '/inicio');
    dice(T.hoyVendiste, 'Ver resumen', T.masVendido);
    cumpleLosLimites();
  });
});

describe('02i · sin notas, «Lo más vendido» se ve sin desplazar', () => {
  it('a 390 × 844, con las dos filas de la cuadrícula del dibujo', async () => {
    // Los siete sueltos del dibujo y «Otro monto».
    const sueltos = ['Bolsa chica', 'Galleta suelta', 'Huevo', 'Jabón cortado', 'Pan', 'Papa', 'Queso'].map(
      (nombre, i) => propio(70 + i, `${nombre} suelto`),
    );
    medirDe(390, 844);
    await abrirCon(servidor, '/inicio', HOY, [...TIENDA_POR_KILO.filter((p) => !p.codigo.startsWith('2')), ...sueltos]);
    await avanzar(500);
    expect(escondidos([T.masVendido, 'S/ 22.00'])).toEqual([]);
  });
});
