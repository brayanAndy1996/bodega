// Anular una venta fiada desde «Venta» (26d) y desde «Venta lista» (08g) (spec 011: CA-24, CA-26 y
// CA-28; plan.md, «Pantallas» y «esto compila y dice mentira»; contrato/valores.md, «Textos al anular
// una venta fiada»). En ningún estado se pide devolver dinero.
import { screen } from 'expo-router/testing-library';

import { avanzar, error, MENSAJE, prepararCelular } from '../acceso/tests/apoyo';
import { ANGEL, CARMEN, CLIENTES, LUCIA } from '../clientes/tests/clientes';
import { fiadoTrabado } from '../clientes/tests/pagos';
import {
  abrirEn,
  fiandoCo01,
  fiar,
  medidasDeSiempre,
  persona,
  TEXTO_010,
} from '../clientes/tests/pantallas';
import {
  elMedioDe,
  enEsePunto,
  pideDevolver,
  TEXTO_011 as T,
} from '../clientes/tests/pantallas-pagos';
import { cerrarApp } from '../productos/tests/catalogo';
import { nombreLeido, teclaAtras } from '../productos/tests/stock';
import {
  abrirRuta,
  dice,
  diceEnOrden,
  hasta,
  hayBoton,
  noDice,
  nombresEnOrden,
  tachados,
  TEXTO_009,
  toqueSeco,
} from './tests/anular';
import { DIA_MS, yaVendida } from './tests/hechas';
import {
  arrancar,
  boton,
  botones,
  cerrar,
  elegir,
  HOY,
  pulsar,
  seLee,
} from './tests/pantallas';
import { apagado } from './tests/sin-senal';
import { CO_01_COMPLETO, fiadoA, irA, LECHE, TIENDA_POR_KILO } from './tests/ventas';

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

beforeEach(() => {
  servidor.productos = TIENDA_POR_KILO;
  servidor.clientes = CLIENTES;
});
/** CA-28: se llama en cada estado. */
const nadaQueDevolver = () => expect(pideDevolver()).toEqual([]);

const pedidos = () => servidor.de('anular_venta').length;
const anuladas = () => servidor.anulaciones().length;
const deuda = ({ id }: { id: string }) => servidor.cliente(id).deuda;
const preguntando = () => hayBoton('Sí, anular');

/** CO-01, S/ 17.00, ya fiada a esa persona. */
const fiada = (cliente = CARMEN, hora = HOY) =>
  yaVendida(servidor, 1, 1700, CO_01_COMPLETO, { pago: fiadoA(cliente), hora });

async function enLaVenta(id: string) {
  const app = await abrirRuta(servidor, `/ventas/${id}`);
  await seLee('Fiaste');
  return app;
}
async function preguntar() {
  await pulsar('Anular venta');
  await hasta(preguntando);
  await avanzar(700);
}
async function siAnular() {
  await pulsar('Sí, anular');
  await avanzar(500);
}
/** De «Cobrar» a «Venta lista», fiándole CO-01 a Carmen. */
async function recienFiada() {
  const app = await fiandoCo01(servidor);
  await elegir(persona('Sra. Carmen'));
  await pulsar('Fiar S/ 17.00 a Sra. Carmen');
  await seLee('Venta registrada');
  await avanzar(500);
  return app;
}

describe('26d · «Venta»', () => {
  it('ofrece anularla, abajo del todo, y ya no dice que no se puede', async () => {
    await enLaVenta(fiada());
    diceEnOrden('Fiaste', 'S/ 17.00', 'Fiado a', 'Sra. Carmen', 'Anular venta');
    expect(nombresEnOrden().at(-1)).toBe('Anular venta');
    noDice(TEXTO_010.noSeAnula, T.noDevuelvas);
    expect(pedidos()).toBe(0);
    nadaQueDevolver();
  });

  it('la pregunta: cuánto se resta y de quién, y que no se devuelve dinero', async () => {
    // Debe 12.50 y estos 17.00: no ha pagado nada de esta.
    await enLaVenta(fiada());
    await preguntar();
    diceEnOrden(
      TEXTO_009.titulo,
      'Se restan S/ 17.00 de lo que debe Sra. Carmen.',
      T.noDevuelvas,
      TEXTO_009.vuelven,
      TEXTO_009.noSeDeshace,
      'Sí, anular',
      'No',
    );
    noDice(T.yaPagoParte, 'Se restará de lo que vendiste');
    nadaQueDevolver();
  });

  it('CO-07 · si ya pagó una parte lo dice, y al terminar queda a favor', async () => {
    servidor.clientes = [{ ...LUCIA, deuda: 0, ultima_vez: null }];
    const id = fiada(LUCIA);
    servidor.otroCelularPaga(LUCIA.id, 1000);
    await enLaVenta(id);
    await preguntar();
    diceEnOrden(
      'Se restan S/ 17.00 de lo que debe Lucía Peña.', T.noDevuelvas, T.yaPagoParte, TEXTO_009.vuelven,
    );
    nadaQueDevolver();
    await siAnular();
    await seLee('Venta anulada');
    diceEnOrden(
      'Venta anulada',
      'Se restaron S/ 17.00 de lo que debía Lucía Peña.',
      T.noDevuelvas,
      'Fiaste',
      'Tiene S/ 10.00 a favor',
      'Listo',
    );
    noDice('Ahora debe', T.yaNoDebe, 'S/ -');
    expect(deuda(LUCIA)).toBe(-1000);
    nadaQueDevolver();
  });

  it.each([
    ['debía otra cosa', CARMEN, 'Ahora debe S/ 12.50'],
    ['solo debía esta', ANGEL, T.yaNoDebe],
  ])('al terminar, si %s', async (_, cliente, queda) => {
    await enLaVenta(fiada(cliente));
    await preguntar();
    noDice(T.yaPagoParte);
    await siAnular();
    await seLee('Venta anulada');
    dice(`Se restaron S/ 17.00 de lo que debía ${cliente.nombre}.`, T.noDevuelvas, queda);
    noDice('a favor', TEXTO_009.titulo);
    expect(tachados('S/ 17.00')).toContain(true);
    expect(botones('Anular venta')).toEqual([]);
    expect(servidor.producto(LECHE.id).stock).toBe(24);
    nadaQueDevolver();
  });

  it('una de ayer: los avisos de siempre, después de los del fiado', async () => {
    await enLaVenta(fiada(CARMEN, HOY - DIA_MS));
    await preguntar();
    diceEnOrden(
      T.noDevuelvas, TEXTO_009.vuelven, 'Se restará de lo que vendiste ayer.', TEXTO_009.noSeDeshace,
    );
  });

  it('si no se sabe el nombre, «de su deuda»', async () => {
    const id = fiada();
    const caido = error(503, 'no_disponible', MENSAJE.noDisponible);
    servidor.responder('listar_clientes', ...Array.from({ length: 9 }, () => caido));
    await enLaVenta(id);
    await preguntar();
    dice('Se restan S/ 17.00 de su deuda.', T.noDevuelvas);
    noDice('undefined', 'null', T.yaPagoParte);
    nadaQueDevolver();
  });

  it('al abrir después una anulada', async () => {
    const id = fiada();
    servidor.otroCelularAnula(id);
    await enLaVenta(id);
    diceEnOrden('Anulada hoy, 10:42 a. m.', 'Se restaron S/ 17.00 de su deuda.', 'Fiaste');
    noDice('Había que');
    expect(tachados('S/ 17.00')).toContain(true);
    expect(botones('Anular venta')).toEqual([]);
    nadaQueDevolver();
  });

  it('409: ya la anuló otro celular. No manda preguntar por ningún dinero', async () => {
    const id = fiada();
    await enLaVenta(id);
    await preguntar();
    servidor.otroCelularAnula(id);
    await siAnular();
    await seLee('ya estaba anulada');
    dice(T.yaEstabaAnulada, 'Anulada hoy');
    // El del servidor habla de devolver.
    noDice(MENSAJE.ventaYaAnulada, 'pregunta si', TEXTO_009.titulo);
    expect(preguntando()).toBe(false);
    expect(botones('Anular venta')).toEqual([]);
    expect(deuda(CARMEN)).toBe(1250);
    nadaQueDevolver();
  });

  it('sin respuesta y mientras se envía, tampoco habla de devolver; se resta una sola vez', async () => {
    await enLaVenta(fiada());
    await preguntar();
    servidor.responder('anular_venta', 'se_pierde');
    await siAnular();
    dice(TEXTO_009.sinRespuesta, 'Se restan S/ 17.00 de lo que debe Sra. Carmen.');
    nadaQueDevolver();
    const soltar = servidor.retener('anular_venta');
    await pulsar('Sí, anular');
    dice('Anulando…');
    nadaQueDevolver();
    soltar('normal');
    await seLee('Venta anulada');
    dice('Ahora debe S/ 12.50');
    expect([anuladas(), deuda(CARMEN)]).toEqual([1, 1250]);
  });

  it('en la cola: dice que todavía no, y no la pide', async () => {
    await abrirEn(servidor, '/inicio');
    const id = await fiadoTrabado(servidor, () => fiar(CARMEN, ...CO_01_COMPLETO));
    await cerrar();
    await arrancar(HOY, `/ventas/${id}`);
    await avanzar(4000);
    await seLee('Fiaste');
    dice(T.enLaCola);
    noDice(TEXTO_010.noSeAnula, 'La podrás anular');
    expect(botones('Anular venta')).toEqual([]);
    expect(pedidos()).toBe(0);
    nadaQueDevolver();
  });

  it('no aceptada: que se tache del cuaderno', async () => {
    await abrirEn(servidor, '/inicio');
    servidor.responder('vender', error(404, 'cliente_no_existe', MENSAJE.clienteNoExiste));
    const id = await fiar(CARMEN, ...CO_01_COMPLETO);
    await cerrar();
    await arrancar(HOY, `/ventas/${id}`);
    await avanzar(1000);
    await seLee('Fiaste');
    dice(T.noAceptado);
    noDice(TEXTO_010.noSeAnula, 'Si devuelves');
    expect(botones('Anular venta')).toEqual([]);
    nadaQueDevolver();
  });

  it('sin internet está apagado y dice por qué', async () => {
    await enLaVenta(fiada());
    servidor.cortado = true;
    await avanzar(31_000);
    expect(apagado('Anular venta')).toBe(true);
    dice(TEXTO_009.anularSinInternet);
    servidor.cortado = false;
    await avanzar(31_000);
    expect(apagado('Anular venta')).toBe(false);
    nadaQueDevolver();
  });

  it('CA-26 · dos toques en el mismo punto no la anulan', async () => {
    await enLaVenta(fiada());
    const anular = await boton('Anular venta');
    const punto = elMedioDe(anular);
    await toqueSeco(anular);
    await hasta(preguntando);
    await toqueSeco(await boton('Sí, anular'));
    const debajoDelDedo = enEsePunto(punto);
    expect(debajoDelDedo.map(nombreLeido)).toEqual(['No']);
    await toqueSeco(debajoDelDedo[0]!);
    await avanzar(2000);
    expect([preguntando(), pedidos(), anuladas()]).toEqual([false, 0, 0]);
  });
});

describe('08g · desde «Venta lista»', () => {
  it('en dos toques, y la deuda cambia en ese instante también en «Fiados»', async () => {
    const app = await recienFiada();
    dice('Ahora debe S/ 29.50');
    // 012: el detalle por WhatsApp va entre «Nueva venta» y el inicio.
    expect(nombresEnOrden()).toEqual(['Nueva venta', 'Enviar detalle por WhatsApp', 'Volver al inicio', 'Anular venta']);
    nadaQueDevolver();
    // Ninguna bajada de clientes contesta desde aquí.
    servidor.retener('listar_clientes');
    await pulsar('Anular venta'); // 1
    const { id } = servidor.ventas()[0]!;
    expect(app.getPathname()).toBe(`/ventas/${id}`);
    await hasta(preguntando);
    await avanzar(700);
    dice('Se restan S/ 17.00 de lo que debe Sra. Carmen.');
    nadaQueDevolver();
    await siAnular(); // 2
    await seLee('Venta anulada');
    dice('Ahora debe S/ 12.50');
    nadaQueDevolver();
    await pulsar('Listo');
    expect(app.getPathname()).toBe('/inicio');
    dice('Última venta', 'Anulada');
    expect(tachados('S/ 17.00')).toEqual([true]);
    nadaQueDevolver();
    await pulsar('Fiados');
    await boton(/^Sra\. Carmen,.*S\/\s12\.50/);
    dice('S/ 29.20');
  });

  it('el botón de atrás no regresa a «Venta registrada»', async () => {
    const atras = teclaAtras();
    const app = await recienFiada();
    await pulsar('Anular venta');
    await hasta(preguntando);
    await avanzar(700);
    await siAnular();
    await seLee('Venta anulada');
    await atras();
    await avanzar(500);
    expect(app.getPathname()).toBe('/inicio');
    expect(screen.queryByText('Venta registrada')).toBeNull();
  });

  it('sin internet, apagado y dice que necesita internet; al enviarse se enciende solo', async () => {
    const app = await fiandoCo01(servidor);
    await elegir(persona('Sra. Carmen'));
    servidor.cortado = true;
    await pulsar('Fiar S/ 17.00 a Sra. Carmen');
    await avanzar(3500);
    expect(apagado('Anular venta')).toBe(true);
    // 012: la línea de abajo nombra también a WhatsApp.
    dice('WhatsApp y anular necesitan internet', 'Ahora debe S/ 29.50');
    nadaQueDevolver();
    await toqueSeco(await boton('Anular venta'));
    await avanzar(300);
    expect(app.getPathname()).toBe('/venta-lista');
    servidor.cortado = false;
    await avanzar(31_000);
    expect(apagado('Anular venta')).toBe(false);
    noDice('WhatsApp y anular necesitan internet');
  });

  it('si no se aceptó, no hay qué anular', async () => {
    await fiandoCo01(servidor);
    await elegir(persona('Sra. Carmen'));
    servidor.responder('vender', error(404, 'cliente_no_existe', MENSAJE.clienteNoExiste));
    await pulsar('Fiar S/ 17.00 a Sra. Carmen');
    await seLee('El servidor no aceptó esta venta.');
    expect(botones('Anular venta')).toEqual([]);
    nadaQueDevolver();
  });
});

it('CA-24 · anulado desde su cuenta, al volver ya no lo debe', async () => {
  fiada();
  const app = await abrirEn(servidor, `/cuenta/${CARMEN.id}`);
  dice('Te debe S/ 29.50');
  await pulsar(/^Se llevó fiado.*S\/\s17\.00/);
  await preguntar();
  await siAnular();
  await seLee('Venta anulada');
  await pulsar('Listo');
  // Sea directo o pasando por «Ventas».
  if (app.getPathname() !== `/cuenta/${CARMEN.id}`) await pulsar('Volver');
  expect(app.getPathname()).toBe(`/cuenta/${CARMEN.id}`);
  dice('Te debe S/ 12.50');
  await boton('Fiado anulado, S/ 17.00');
});

it('una pagada sigue diciendo qué devolver, sin nada de deudas', async () => {
  const id = yaVendida(servidor, 1, 1700, CO_01_COMPLETO, { hora: HOY });
  await abrirEn(servidor, `/ventas/${id}`);
  await seLee('Cobraste');
  await preguntar();
  dice('Devuelve S/ 17.00 con tu Yape o Plin. La app no lo hace sola.');
  noDice('Se restan', T.noDevuelvas, 'deuda');
  await siAnular();
  await seLee('Venta anulada');
  dice('Devuelve S/ 17.00');
  noDice('Se restaron', T.noDevuelvas, 'Ahora debe', T.yaNoDebe);
});
