// CA-14 y CA-15 en la pregunta (spec 016): «¿Quitar este gasto?».
import { fireEvent } from 'expo-router/testing-library';

import { avanzar, prepararCelular, uuid, volverDelFondo } from '../acceso/tests/apoyo';
import { elMartes } from '../acceso/tests/resumen';
import { medidasDeSiempre, medirDe } from '../clientes/tests/pantallas';
import { cerrarApp } from '../productos/tests/catalogo';
import { teclaAtras } from '../productos/tests/stock';
import { desdeAbajo } from '../ventas/tests/alturas';
import { dice, diceEnOrden, noDice, toqueSeco } from '../ventas/tests/anular';
import { boton, botones, HOY } from '../ventas/tests/pantallas';
import { irA, TIENDA_POR_KILO } from '../ventas/tests/ventas';
import {
  abrirGastos,
  ANOTAR,
  apagado,
  enviados,
  filasDeGasto,
  lasCompras,
  losGastos,
  paginas,
  preguntar,
  T,
  tocarY,
} from './tests/apoyo';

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
  servidor.productos = TIENDA_POR_KILO;
  servidor.resumen = elMartes();
  servidor.gastos = losGastos();
  servidor.comprasDelDueno = lasCompras();
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

afterEach(medidasDeSiempre);

const LUZ = uuid(300_003);
const PEDIDO = [`PUT /v1/dueno/gastos/${LUZ}/anulacion`, '{}'];
const FILA_LUZ = 'Quitar Luz, S/ 86.40, 15 de diciembre';

it('CA-14 · pregunta antes, con sus textos, y todavía no pide nada', async () => {
  await abrirGastos(servidor);
  await preguntar('Luz');
  diceEnOrden(T.pregunta, 'Luz', 'S/ 86.40', '15 de diciembre', T.dejaDeSumar, T.si, T.no);
  expect(servidor.de('quitar_gasto')).toEqual([]);
});

it('CA-14 · «Sí, quitar» lo quita, lo dice y rehace la suma', async () => {
  await abrirGastos(servidor);
  await preguntar('Luz');
  await tocarY(T.si);
  expect(enviados(servidor, 'quitar_gasto')).toEqual([PEDIDO]);
  dice(T.quitaste, 'S/ 376.50', '3 gastos');
  noDice(T.pregunta);
  expect(filasDeGasto()).not.toContain(FILA_LUZ);
});

it('CA-14 · «Sí, quitar» no responde en sus primeros 600 milisegundos', async () => {
  await abrirGastos(servidor);
  await fireEvent.press(await boton(FILA_LUZ));
  const si = await boton(T.si);
  await toqueSeco(si);
  await avanzar(550);
  await toqueSeco(await boton(T.si));
  await avanzar(20);
  expect(servidor.de('quitar_gasto')).toEqual([]);
  await avanzar(80);
  await toqueSeco(await boton(T.si));
  await avanzar(300);
  expect(servidor.de('quitar_gasto')).toHaveLength(1);
});

it('CA-14 · otra pregunta vuelve a esperar los 600 milisegundos', async () => {
  await abrirGastos(servidor);
  await preguntar('Luz');
  await tocarY(T.no, 400);
  await fireEvent.press(await boton(FILA_LUZ));
  await toqueSeco(await boton(T.si));
  await avanzar(300);
  expect(servidor.de('quitar_gasto')).toEqual([]);
});

it.each([
  [360, 640],
  [390, 844],
])('CA-14 · a %i × %i, «No» queda donde estaba «Anotar gasto», donde nunca hay una fila', async (ancho, alto) => {
  medirDe(ancho, alto);
  await abrirGastos(servidor);
  const anotar = desdeAbajo(await boton(ANOTAR));
  await preguntar('Luz');
  const no = desdeAbajo(await boton(T.no));
  const medio = (no.desde + no.hasta) / 2;
  expect(medio).toBeGreaterThanOrEqual(anotar.desde);
  expect(medio).toBeLessThanOrEqual(anotar.hasta);
  // «Sí, quitar» no cae donde estaba el botón.
  expect(desdeAbajo(await boton(T.si)).desde).toBeGreaterThanOrEqual(anotar.hasta);
});

it('CA-14 · «No» y «atrás» cierran sin quitar nada', async () => {
  const atras = teclaAtras();
  await abrirGastos(servidor);
  await preguntar('Luz');
  await tocarY(T.no);
  noDice(T.pregunta);
  await preguntar('Luz');
  await atras();
  noDice(T.pregunta, T.quitaste);
  dice(T.titulo, 'S/ 462.90');
  expect(servidor.de('quitar_gasto')).toEqual([]);
});

it('CA-14 · dos toques seguidos en «Sí, quitar» piden una vez', async () => {
  await abrirGastos(servidor);
  await preguntar('Luz');
  const soltar = servidor.retener('quitar_gasto');
  const si = await boton(T.si);
  await toqueSeco(si);
  await toqueSeco(si);
  await avanzar(300);
  expect(servidor.de('quitar_gasto')).toHaveLength(1);
  // Mientras se quita no se puede salir de la pregunta.
  expect(apagado(await boton(T.no))).toBe(true);
  soltar('normal');
  await avanzar(300);
  dice(T.quitaste);
});

it.each(['sin_conexion', 'se_pierde'] as const)(
  'CA-14 · %s: lo dice, y repetir lleva el mismo pedido y quita uno solo',
  async (falla) => {
    await abrirGastos(servidor);
    await preguntar('Luz');
    servidor.responder('quitar_gasto', falla);
    await tocarY(T.si);
    dice(T.sinRespuestaAlQuitar, T.pregunta);
    await tocarY(T.si);
    expect(enviados(servidor, 'quitar_gasto')).toEqual([PEDIDO, PEDIDO]);
    dice(T.quitaste, 'S/ 376.50', '3 gastos');
  },
);

it('CA-14 · «No» después de una duda pide la lista otra vez', async () => {
  await abrirGastos(servidor);
  await preguntar('Luz');
  servidor.responder('quitar_gasto', 'se_pierde');
  await tocarY(T.si);
  const antes = paginas(servidor, 'ver_gastos').length;
  await tocarY(T.no);
  expect(paginas(servidor, 'ver_gastos').length).toBe(antes + 1);
  dice('S/ 376.50');
  expect(filasDeGasto()).not.toContain(FILA_LUZ);
});

it('CA-14 · 404: el mensaje del servidor, y la lista se pide otra vez', async () => {
  await abrirGastos(servidor);
  await preguntar('Luz');
  servidor.gastos = servidor.gastos.filter((g) => g.id !== LUZ);
  const antes = paginas(servidor, 'ver_gastos').length;
  await tocarY(T.si);
  dice('Ese gasto no está en tus cuentas.', 'S/ 376.50');
  noDice(T.pregunta, T.quitaste);
  expect(paginas(servidor, 'ver_gastos').length).toBe(antes + 1);
});

it('CA-14 · 403: queda el mensaje del servidor y nada más', async () => {
  await abrirGastos(servidor);
  await preguntar('Luz');
  servidor.esVendedor = true;
  await tocarY(T.si);
  dice('dueño');
  noDice(T.pregunta, 'Gastaste', 'S/ 462.90', 'Bolsas');
  expect(botones(ANOTAR)).toEqual([]);
});

it('CA-15 · sin internet la pregunta lo dice y «Sí, quitar» está apagado; al volver se enciende', async () => {
  await abrirGastos(servidor);
  servidor.cortado = true;
  await volverDelFondo(61);
  await preguntar('Luz');
  dice(T.necesita);
  expect(apagado(await boton(T.si))).toBe(true);
  expect(apagado(await boton(T.no))).toBe(false);
  const antes = servidor.de('quitar_gasto').length;
  await tocarY(T.si);
  expect(servidor.de('quitar_gasto')).toHaveLength(antes);
  servidor.cortado = false;
  await avanzar(31_000);
  noDice(T.necesita);
  expect(apagado(await boton(T.si))).toBe(false);
  await tocarY(T.si);
  dice(T.quitaste);
});
