// 30 «Pago», la hoja sobre «Cuenta», y anularlo (spec 011: CA-23 a CA-26; plan.md, «Pantallas»;
// contrato/valores.md, «Textos de «Cuenta», y el pago»; docs/diseno 30).
import { avanzar, error, MENSAJE, prepararCelular } from '../acceso/tests/apoyo';
import { cerrarApp } from '../productos/tests/catalogo';
import { nombreLeido } from '../productos/tests/stock';
import {
  dice,
  diceEnOrden,
  hasta,
  hayBoton,
  noDice,
  nombresEnOrden,
  tachados,
  toqueSeco,
} from '../ventas/tests/anular';
import { botonAtras } from '../ventas/tests/hojas';
import { boton, botones, HOY, pulsar, seLee } from '../ventas/tests/pantallas';
import { apagado } from '../ventas/tests/sin-senal';
import { irA } from '../ventas/tests/ventas';
import { CARMEN, JULIO } from './tests/clientes';
import { abrirEn, hay, medidasDeSiempre, medirDe, persona } from './tests/pantallas';
import {
  carmenPagoUnaParte,
  elMedioDe,
  enElPago,
  enEsePunto,
  julioPagoTodo,
  TEXTO_011 as T,
} from './tests/pantallas-pagos';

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
});
afterEach(async () => {
  medidasDeSiempre();
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const pedidos = () => servidor.de('anular_pago').length;
const anulaciones = (id = JULIO.id) =>
  servidor.cuentas(id).filter((m) => m.tipo === 'anulacion').length;
const deuda = (id = JULIO.id) => servidor.cliente(id).deuda;
const preguntando = () => hayBoton('Sí, anular');

/** Con la hoja abierta, la pregunta a la vista y pasados sus primeros 600 ms. */
async function preguntar() {
  await pulsar('Anular pago');
  await hasta(preguntando);
  await avanzar(700);
}
async function siAnular() {
  await pulsar('Sí, anular');
  await avanzar(500);
}
/** Julio debía 8.57 y pagó 8.50 en efectivo; la pregunta por ese pago. */
async function preguntandoPorJulio() {
  const pago = julioPagoTodo(servidor);
  const app = await enElPago(servidor);
  await preguntar();
  return { app, pago };
}

describe('CA-25 · la hoja', () => {
  it('cuánto, cómo, cuándo y su redondeo; con ella abierta no se toca lo de atrás', async () => {
    julioPagoTodo(servidor);
    const app = await enElPago(servidor);
    diceEnOrden(
      'Movimientos', 'Pago', 'S/ 8.50', 'En efectivo · ayer, 6:15 p. m.', 'más S/ 0.07 de redondeo',
      'Anular pago',
    );
    noDice(T.pregunta, 'Anulado');
    expect(hay('Volver') + hay(/^Corregir a/) + hay(/^Pagó en/)).toBe(0);
    await pulsar('Cerrar');
    expect(hay('Anular pago')).toBe(0);
    await boton('Volver');
    expect(app.getPathname()).toBe(`/cuenta/${JULIO.id}`);
    expect(pedidos()).toBe(0);
  });

  it('sin redondeo no lo nombra', async () => {
    carmenPagoUnaParte(servidor);
    await enElPago(servidor, CARMEN);
    dice('S/ 10.00', 'En efectivo · ayer, 6:15 p. m.');
    noDice('redondeo', 'S/ 0.00');
  });

  it('el botón de atrás la cierra, y no la pantalla', async () => {
    const atras = botonAtras();
    julioPagoTodo(servidor);
    const app = await enElPago(servidor);
    await atras();
    expect(hay('Anular pago')).toBe(0);
    expect(app.getPathname()).toBe(`/cuenta/${JULIO.id}`);
    dice('Movimientos');
  });

  it('dos toques en el pago abren una sola', async () => {
    julioPagoTodo(servidor);
    await abrirEn(servidor, `/cuenta/${JULIO.id}`);
    const pago = await boton(/^Pagó en efectivo/);
    await toqueSeco(pago);
    await toqueSeco(pago);
    await avanzar(500);
    expect(botones('Anular pago')).toHaveLength(1);
    await pulsar('Cerrar');
    expect(hay('Anular pago')).toBe(0);
  });

  it('uno ya anulado: cuándo, tachado y sin botón', async () => {
    servidor.otroCelularAnulaPago(julioPagoTodo(servidor));
    await abrirEn(servidor, `/cuenta/${JULIO.id}`);
    await pulsar('Pago anulado, S/ 8.50');
    await boton('Cerrar');
    diceEnOrden('Movimientos', 'S/ 8.50', 'En efectivo · ayer, 6:15 p. m.', 'Anulado hoy, 10:42 a. m.');
    expect(tachados('S/ 8.50')).toEqual([true]);
    expect(hay('Anular pago')).toBe(0);
    noDice('redondeo', T.paraAnular);
  });
});

describe('la pregunta', () => {
  it('cuánto vuelve, con el redondeo, y qué pasa', async () => {
    await preguntandoPorJulio();
    diceEnOrden(T.pregunta, 'Vuelven S/ 8.57 a su deuda.', T.soloSi, 'Sí, anular', 'No');
    expect(nombresEnOrden().slice(-2)).toEqual(['Sí, anular', 'No']);
    expect(hay('Anular pago')).toBe(0);
    expect(pedidos()).toBe(0);
  });

  it.each(['«No»', 'el botón de atrás', '«Cerrar»'])('%s no cambia nada, y se puede volver a preguntar', async (como) => {
    const atras = botonAtras();
    await preguntandoPorJulio();
    if (como === '«No»') await pulsar('No');
    else if (como === '«Cerrar»') await pulsar('Cerrar');
    else await atras();
    await avanzar(500);
    noDice(T.pregunta);
    expect(preguntando()).toBe(false);
    if (hay('Anular pago') === 0) await pulsar(/^Pagó en efectivo/);
    await preguntar();
    expect(pedidos()).toBe(0);
    await siAnular();
    expect(anulaciones()).toBeGreaterThan(0);
  });
});

/** Lo que sigue pintado detrás de la hoja (la barra de abajo) no recibe ese toque. */
const esDeLaBarra = (nombre: string) =>
  ['Inicio', 'Productos', 'Escanear', 'Fiados', 'Resumen'].includes(nombre);

describe('CA-26 · dos toques rápidos en el mismo punto', () => {
  it.each([
    [390, 844],
    [360, 640],
  ])('en %i × %i, donde estaba «Anular pago» queda «No»: no se anula', async (ancho, alto) => {
    medirDe(ancho, alto);
    julioPagoTodo(servidor);
    await enElPago(servidor);
    const anular = await boton('Anular pago');
    const punto = elMedioDe(anular);
    await toqueSeco(anular);
    await hasta(preguntando);
    const debajoDelDedo = enEsePunto(punto).filter((e) => !esDeLaBarra(nombreLeido(e)));
    expect(debajoDelDedo.map(nombreLeido)).toEqual(['No']);
    await toqueSeco(debajoDelDedo[0]!);
    await avanzar(2000);
    expect(preguntando()).toBe(false);
    expect([pedidos(), anulaciones(), deuda()]).toEqual([0, 0, 0]);
  });

  it('«Sí, anular» no responde en sus primeros 600 milisegundos', async () => {
    julioPagoTodo(servidor);
    await enElPago(servidor);
    await toqueSeco(await boton('Anular pago'));
    await hasta(preguntando);
    await toqueSeco(await boton('Sí, anular'));
    await avanzar(550);
    await toqueSeco(await boton('Sí, anular'));
    await avanzar(10);
    expect(pedidos()).toBe(0);
    await avanzar(100);
    await toqueSeco(await boton('Sí, anular'));
    await avanzar(500);
    expect(pedidos()).toBe(1);
    expect(deuda()).toBe(857);
  });
});
describe('CA-24 · anulado', () => {
  it('se cierra y «Cuenta» lo dice; la deuda cambia en ese instante, también en «Fiados»', async () => {
    julioPagoTodo(servidor);
    const app = await abrirEn(servidor, '/fiados');
    dice('Nadie te debe.');
    await pulsar(persona('Don Julio del 302'));
    await pulsar(/^Pagó en efectivo/);
    await preguntar();
    // Ninguna bajada de clientes contesta: lo nuevo solo puede venir de la respuesta.
    servidor.retener('listar_clientes');
    await siAnular();
    expect(preguntando()).toBe(false);
    expect(hay('Cerrar')).toBe(0);
    diceEnOrden('Te debe S/ 8.57', 'Pago anulado. Ahora debe S/ 8.57.', 'Movimientos');
    await boton('Registrar pago');
    await boton('Pago anulado, S/ 8.50');
    expect(tachados('− S/ 8.50')).toEqual([true]);
    noDice('de redondeo');
    await pulsar('Volver');
    expect(app.getPathname()).toBe('/fiados');
    dice('1 cliente te debe');
    await boton(/^Don Julio del 302,.*S\/\s8\.57/);
  });

  it('si queda a favor, no dice que debe', async () => {
    servidor.clientes = [{ ...CARMEN, deuda: 0, ultima_vez: null }];
    const venta = servidor.otroCelularFia(CARMEN.id, 1700, HOY - 3_600_000);
    servidor.otroCelularPaga(CARMEN.id, 300, 'tarjeta', HOY - 1_800_000);
    servidor.otroCelularPaga(CARMEN.id, 1000, 'efectivo', HOY - 60_000);
    servidor.otroCelularAnula(venta);
    await enElPago(servidor, CARMEN);
    await preguntar();
    await siAnular();
    dice('Pago anulado.', 'Tiene a favor');
    expect(deuda(CARMEN.id)).toBe(-300);
    noDice('Ahora debe', 'S/ -');
  });

  it('mientras se envía dice «Anulando…», no se cierra y no sale otro pedido', async () => {
    const atras = botonAtras();
    const { app } = await preguntandoPorJulio();
    const soltar = servidor.retener('anular_pago');
    await pulsar('Sí, anular');
    await seLee('Anulando…');
    for (const nombre of ['Anulando…', 'No', 'Cerrar', 'Sí, anular']) {
      for (const uno of botones(nombre)) await toqueSeco(uno);
    }
    await atras();
    await avanzar(1000);
    dice('Anulando…');
    expect(app.getPathname()).toBe(`/cuenta/${JULIO.id}`);
    expect(pedidos()).toBe(1);
    soltar('normal');
    await seLee('Pago anulado.');
  });

  it('sin respuesta lo dice, la pregunta sigue, y otro toque no lo anula dos veces', async () => {
    await preguntandoPorJulio();
    servidor.responder('anular_pago', 'se_pierde');
    await siAnular();
    dice(T.sinRespuestaAlAnular, T.pregunta);
    noDice('Pago anulado.');
    await siAnular();
    await seLee('Pago anulado.');
    expect(deuda()).toBe(857);
    // El pago y su redondeo, una vez cada uno.
    expect(anulaciones()).toBe(2);
  });

  it('un vendedor: lo dice, y la deuda sigue', async () => {
    await preguntandoPorJulio();
    servidor.responder('anular_pago', error(403, 'solo_dueno', MENSAJE.soloDueno));
    await siAnular();
    dice(T.soloDueno);
    noDice(MENSAJE.soloDueno, 'Pago anulado.');
    expect(deuda()).toBe(0);
  });

  it.each([
    [404, 'pago_no_existe', MENSAJE.pagoNoExiste],
    [503, 'no_disponible', MENSAJE.noDisponible],
  ])('%i: lo que dice el servidor', async (status, codigo, mensaje) => {
    await preguntandoPorJulio();
    servidor.responder('anular_pago', error(status, codigo, mensaje));
    await siAnular();
    await seLee(mensaje);
    noDice('Pago anulado.');
  });

  it('si otro celular ya lo anuló, queda anulado sin asustar', async () => {
    const { pago } = await preguntandoPorJulio();
    servidor.otroCelularAnulaPago(pago);
    await siAnular();
    await seLee('Pago anulado. Ahora debe S/ 8.57.');
    expect(anulaciones()).toBe(2);
  });
});

it('CA-23 · sin internet «Anular pago» está apagado y dice por qué; se enciende solo', async () => {
  julioPagoTodo(servidor);
  await enElPago(servidor);
  servidor.cortado = true;
  await avanzar(31_000);
  dice(T.paraAnular, 'S/ 8.50');
  expect(apagado('Anular pago')).toBe(true);
  await toqueSeco(await boton('Anular pago'));
  await avanzar(700);
  expect(preguntando()).toBe(false);
  servidor.cortado = false;
  await avanzar(31_000);
  noDice(T.paraAnular);
  expect(apagado('Anular pago')).toBe(false);
});
