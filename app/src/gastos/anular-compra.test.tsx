// CA-20 en la app (spec 023): «¿Anular esta compra?», desde la hoja «Compra» (contrato/valores.md, «Textos»,
// «Anular»; pantalla 52).
import { avanzar, prepararCelular, uuid, volverDelFondo } from '../acceso/tests/apoyo';
import { elMartes } from '../acceso/tests/resumen';
import { medidasDeSiempre, medirDe } from '../clientes/tests/pantallas';
import { cumpleLosLimites } from '../clientes/tests/pantallas-pagos';
import { cerrarApp } from '../productos/tests/catalogo';
import { PAN, PAPA, teclaAtras } from '../productos/tests/stock';
import { abrirCon } from '../resumen/tests/apoyo';
import { dice, diceEnOrden, noDice, toqueSeco } from '../ventas/tests/anular';
import { boton, botones, HOY, pulsar } from '../ventas/tests/pantallas';
import { irA, LECHE, TIENDA_POR_KILO } from '../ventas/tests/ventas';
import {
  abrirCompra,
  apagado,
  C,
  enviados,
  lado,
  lasComprasDe023,
  losGastos,
  paginas,
  preguntarSiAnula,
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

const conStock = (id: string, stock: number) =>
  TIENDA_POR_KILO.map((p) => (p.id === id ? { ...p, stock } : p));

let bodega: typeof TIENDA_POR_KILO;
let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  jest.useFakeTimers();
  irA(HOY);
  servidor = prepararCelular();
  // Había 46 panes, y llegaron 50.
  bodega = conStock(PAN.id, 96);
  servidor.resumen = elMartes();
  servidor.gastos = losGastos();
  servidor.comprasDelDueno = lasComprasDe023(LECHE.id);
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

afterEach(medidasDeSiempre);

const LOS_PANES = uuid(400_001);
const PEDIDO = [`PUT /v1/dueno/compras/${LOS_PANES}/anulacion`, '{}'];

/** La pregunta por esa compra, cuando «Sí, anular» ya responde. */
async function preguntarPor(nombre = /^Pan francés/) {
  await abrirCon(servidor, '/gastos', HOY, bodega);
  await lado('Compras');
  await abrirCompra(nombre);
  await preguntarSiAnula();
}

/** El stock que tiene la app, sin pedirle nada al servidor. */
const enElCelular = (id: string) =>
  jest
    .requireActual<typeof import('../productos/catalogo')>('../productos/catalogo')
    .verCatalogo()
    .productos.find((p) => p.id === id)?.stock;

it('pregunta antes, con sus textos en su orden, y todavía no pide nada', async () => {
  await preguntarPor();
  diceEnOrden(C.pregunta, 'Pan francés', '· 50', 'S/ 10.00', 'Hoy', C.quePasa, C.si, C.no);
  expect(servidor.de('anular_compra')).toEqual([]);
});

it('«Sí, anular» la anula: dice cuántos hay, y la suma y la lista son otras', async () => {
  await preguntarPor();
  await tocarY(C.si);
  expect(enviados(servidor, 'anular_compra')).toEqual([PEDIDO]);
  dice(C.hay('46'), 'S/ 87.00', '4 compras');
  noDice(C.pregunta);
  expect(botones(/^Pan francés/)).toEqual([]);
});

it('el stock nuevo llega al catálogo del celular sin bajar la lista otra vez', async () => {
  await preguntarPor();
  expect(enElCelular(PAN.id)).toBe(96);
  servidor.responder('listar_productos', 'sin_conexion');
  await tocarY(C.si);
  expect(enElCelular(PAN.id)).toBe(46);
});

it('si lo contaron después, dice que el stock no cambió', async () => {
  servidor.contadosDespues.add(PAN.id);
  await preguntarPor();
  await tocarY(C.si);
  dice(C.sinRestar);
  noDice('Ahora la app dice que hay');
  expect(enElCelular(PAN.id)).toBe(96);
});

it('una por kilo dice sus kilos', async () => {
  bodega = conStock(PAPA.id, 22_500);
  await preguntarPor(/^Papa amarilla/);
  await tocarY(C.si);
  dice(C.hay('2.5 kg'));
});

it('la de María, sin lo pagado, también se anula', async () => {
  await preguntarPor(/^Gaseosa/);
  diceEnOrden(C.pregunta, 'Gaseosa 500 ml', '· 6', '20 de diciembre');
  await tocarY(C.si);
  dice(C.hay('18'), 'S/ 97.00', '4 compras', '1 sin lo que pagaste');
});

it('«Sí, anular» no responde en sus primeros 600 milisegundos', async () => {
  await abrirCon(servidor, '/gastos', HOY, bodega);
  await lado('Compras');
  await abrirCompra(/^Pan francés/);
  await toqueSeco(await boton(C.anular));
  await avanzar(300);
  await toqueSeco(await boton(C.si));
  await avanzar(200);
  expect(servidor.de('anular_compra')).toEqual([]);
  await avanzar(400);
  await tocarY(C.si);
  expect(servidor.de('anular_compra')).toHaveLength(1);
});

it('«No» y «atrás» no anulan nada', async () => {
  const atras = teclaAtras();
  await preguntarPor();
  await tocarY(C.no);
  noDice(C.pregunta);
  if (botones('Cerrar').length) await tocarY('Cerrar');
  await abrirCompra(/^Pan francés/);
  await preguntarSiAnula();
  await atras();
  noDice(C.pregunta, 'Listo.');
  dice('S/ 97.00');
  expect(servidor.de('anular_compra')).toEqual([]);
});

it('dos toques piden una vez; mientras tanto dice «Anulando…» y no se puede salir', async () => {
  const atras = teclaAtras();
  await preguntarPor();
  const soltar = servidor.retener('anular_compra');
  const si = await boton(C.si);
  await toqueSeco(si);
  await toqueSeco(si);
  await avanzar(300);
  dice(C.anulando);
  expect(apagado(await boton(C.no))).toBe(true);
  await atras();
  dice(C.pregunta);
  expect(servidor.de('anular_compra')).toHaveLength(1);
  soltar('normal');
  await avanzar(300);
  dice(C.hay('46'));
});

it.each(['sin_conexion', 'se_pierde'] as const)(
  '%s: lo dice, y repetir lleva el mismo pedido y resta una sola vez',
  async (falla) => {
    await preguntarPor();
    servidor.responder('anular_compra', falla);
    await tocarY(C.si);
    dice(C.sinRespuesta, C.pregunta);
    await tocarY(C.si);
    expect(enviados(servidor, 'anular_compra')).toEqual([PEDIDO, PEDIDO]);
    dice(C.hay('46'), '4 compras');
    expect(enElCelular(PAN.id)).toBe(46);
  },
);

it('«No» después de una duda pide la lista otra vez', async () => {
  await preguntarPor();
  servidor.responder('anular_compra', 'se_pierde');
  await tocarY(C.si);
  const antes = paginas(servidor, 'ver_compras').length;
  await tocarY(C.no);
  expect(paginas(servidor, 'ver_compras').length).toBeGreaterThan(antes);
  if (botones('Cerrar').length) await tocarY('Cerrar');
  dice('S/ 87.00', '4 compras');
});

it('404: el mensaje del servidor, y la lista se pide otra vez', async () => {
  await preguntarPor();
  servidor.comprasDelDueno = servidor.comprasDelDueno.slice(1);
  await tocarY(C.si);
  dice('Esa compra no está en tus cuentas.', 'S/ 87.00');
  noDice('Listo.');
});

it('403: queda el mensaje del servidor y ninguna compra a la vista', async () => {
  await preguntarPor();
  servidor.esVendedor = true;
  await tocarY(C.si);
  dice('dueño');
  noDice(C.pregunta, 'Compraste', 'Pan francés');
});

it('sin internet la pregunta lo dice y «Sí, anular» está apagado; al volver se enciende', async () => {
  await preguntarPor();
  servidor.cortado = true;
  await volverDelFondo(61);
  dice(T.necesita);
  expect(apagado(await boton(C.si))).toBe(true);
  expect(apagado(await boton(C.no))).toBe(false);
  await tocarY(C.si);
  expect(servidor.de('anular_compra')).toEqual([]);
  servidor.cortado = false;
  await avanzar(31_000);
  expect(apagado(await boton(C.si))).toBe(false);
  await tocarY(C.si);
  dice(C.hay('46'));
});

it('el «Resumen» que se había visto se pide otra vez, sin esperar', async () => {
  await abrirCon(servidor, '/resumen', HOY, bodega);
  await pulsar(T.ver);
  await lado('Compras');
  await abrirCompra(/^Pan francés/);
  await preguntarSiAnula();
  await tocarY(C.si);
  const antes = servidor.de('ver_resumen_dueno').length;
  await pulsar('Volver');
  expect(servidor.de('ver_resumen_dueno').length).toBe(antes + 1);
});

it.each([
  [360, 640],
  [390, 844],
])('a %i × %i el aviso de que no se restó cumple los límites', async (ancho, alto) => {
  medirDe(ancho, alto);
  servidor.contadosDespues.add(PAN.id);
  await preguntarPor();
  await tocarY(C.si);
  dice(C.sinRestar);
  cumpleLosLimites();
});

it.each([
  [360, 640],
  [390, 844],
])('a %i × %i la pregunta cumple los límites, también sin respuesta', async (ancho, alto) => {
  medirDe(ancho, alto);
  servidor.comprasDelDueno = [
    {
      ...servidor.comprasDelDueno[0]!,
      nombre: 'Pan francés de masa madre recién horneado, en bolsa',
      cantidad: 99_999,
      pagado: 9_999_999,
    },
  ];
  await preguntarPor();
  cumpleLosLimites();
  servidor.responder('anular_compra', 'sin_conexion');
  await tocarY(C.si);
  dice(C.sinRespuesta);
  cumpleLosLimites();
});
