// CA-11 (spec 016): la tarjeta «Gastos» de «Resumen». Cifras de contrato/valores.md, «Los gastos de la
// bodega», escritas a mano.
import { avanzar, prepararCelular, tocable, volverDelFondo } from '../acceso/tests/apoyo';
import { conHoy, elMartes } from '../acceso/tests/resumen';
import { cerrarApp } from '../productos/tests/catalogo';
import { abrirCon, pedidos, periodo } from '../resumen/tests/apoyo';
import { dice, diceEnOrden, noDice } from '../ventas/tests/anular';
import { botones, HOY, pulsar } from '../ventas/tests/pantallas';
import { irA, TIENDA_POR_KILO } from '../ventas/tests/ventas';
import {
  abrirHoja,
  enviar,
  lasCompras,
  llenar,
  losGastos,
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

/** El martes con otros gastos en cada periodo, escritos a mano. */
const conGastos = (hoy: number, semana: number, mes: number) => {
  const r = elMartes();
  r.de_hoy.gastos = hoy;
  r.de_7_dias.gastos = semana;
  r.del_mes.gastos = mes;
  return r;
};

it.each([
  ['Hoy', 'S/ 12.00'],
  ['7 días', 'S/ 26.50'],
  ['Este mes', 'S/ 462.90'],
] as const)('CA-11 · %s: dice lo gastado, que no está restado y «Ver gastos»', async (cual, monto) => {
  await abrirCon(servidor);
  await periodo(cual);
  diceEnOrden('Gastos', monto, T.noRestados, T.ver);
  await tocable(T.ver);
  noDice(T.noAnotaste, T.anotarUno);
});

it('CA-11 · sin gastos en el periodo: lo dice y ofrece anotar uno', async () => {
  servidor.resumen = conGastos(0, 2650, 46290);
  await abrirCon(servidor);
  diceEnOrden('Gastos', T.noAnotaste, T.anotarUno);
  noDice(T.noRestados, T.ver);
  await periodo('7 días');
  diceEnOrden('Gastos', 'S/ 26.50', T.noRestados, T.ver);
});

it('CA-11 · sin ventas y con la ganancia vacía, los gastos van igual', async () => {
  const r = conHoy({ ventas: 0, vendido: 0, efectivo: 0, mas_vendidos: [] }, null, 0);
  r.de_hoy.gastos = 1200;
  servidor.resumen = r;
  await abrirCon(servidor);
  diceEnOrden('Gastos', 'S/ 12.00', T.noRestados);
});

it.each([
  [T.ver, () => elMartes()],
  [T.anotarUno, () => conGastos(0, 0, 0)],
])('CA-11 · «%s» lleva a «Gastos y compras»', async (enlace, resumen) => {
  servidor.resumen = resumen();
  const app = await abrirCon(servidor);
  await pulsar(enlace);
  expect(app.getPathname()).toBe('/gastos');
  dice(T.titulo, 'Gastaste', 'S/ 462.90', '4 gastos');
});

it('CA-11 · quien recibe 403 no ve la tarjeta', async () => {
  servidor.esVendedor = true;
  await abrirCon(servidor);
  for (const cual of ['Hoy', '7 días', 'Este mes'] as const) {
    await periodo(cual);
    noDice('Gastos', T.noRestados, T.noAnotaste, T.ver, T.anotarUno);
  }
  expect(servidor.de('ver_gastos')).toEqual([]);
});

it('CA-11 · al dueño que deja de serlo se le quita la tarjeta', async () => {
  await abrirCon(servidor);
  dice(T.noRestados);
  servidor.esVendedor = true;
  await volverDelFondo(61);
  noDice(T.noRestados, T.ver, 'S/ 12.00');
});

it('CA-11 · tras anotar, «Resumen» cambia sin esperar el minuto', async () => {
  const app = await abrirCon(servidor);
  await pulsar(T.ver);
  await abrirHoja();
  await llenar('Luz', '5');
  const antes = pedidos(servidor)[0];
  // Lo que el servidor contestará ya con esos S/ 5.00.
  servidor.resumen = conGastos(1700, 3150, 46790);
  await enviar();
  await pulsar('Volver');
  expect(app.getPathname()).toBe('/resumen');
  dice('S/ 17.00');
  noDice('S/ 12.00');
  expect(pedidos(servidor)[0]).toBe(antes + 1);
});

it('CA-11 · tras quitar, «Resumen» cambia sin esperar el minuto', async () => {
  await abrirCon(servidor);
  await pulsar(T.ver);
  await preguntar('Bolsas');
  const antes = pedidos(servidor)[0];
  servidor.resumen = conGastos(0, 1450, 45090);
  await tocarY(T.si);
  await pulsar('Volver');
  dice(T.noAnotaste);
  noDice('S/ 12.00');
  expect(pedidos(servidor)[0]).toBe(antes + 1);
});

it('CA-11 · sin anotar ni quitar, volver no pide otra vez antes del minuto', async () => {
  await abrirCon(servidor);
  await pulsar(T.ver);
  await abrirHoja();
  await tocarY('Cerrar');
  const antes = pedidos(servidor)[0];
  await pulsar('Volver');
  await avanzar(1000);
  expect(pedidos(servidor)[0]).toBe(antes);
});

it('CA-11 · un 409 al anotar dice que la lista era otra: la cifra siguiente no espera', async () => {
  await abrirCon(servidor);
  await pulsar(T.ver);
  await abrirHoja();
  await llenar('Luz', '5');
  servidor.responder('anotar_gasto', {
    status: 409,
    cuerpo: { codigo: 'gasto_ya_guardado', mensaje: 'Ese gasto ya se había anotado con otros datos. Míralo en tu lista.' },
  });
  await enviar();
  await tocarY('Cerrar');
  const antes = pedidos(servidor)[0];
  await pulsar('Volver');
  await avanzar(500);
  expect(pedidos(servidor)[0]).toBe(antes + 1);
  expect(botones(T.ver)).toHaveLength(1);
});
