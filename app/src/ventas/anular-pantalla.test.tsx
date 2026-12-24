// Anular desde la pantalla (spec 009: CA-15, CA-16, CA-17 y CA-19 a CA-21; plan.md, «Pantallas»;
// valores.md, «Cuánto dinero devolver» y «Mensajes»; docs/diseno 26).
import { fireEvent, screen } from 'expo-router/testing-library';

import {
  avanzar,
  error,
  MENSAJE,
  prepararCelular,
} from '../acceso/tests/apoyo';
import { verCatalogo } from '../productos/catalogo';
import { teclaAtras } from '../productos/tests/stock';
import {
  abrirRuta,
  dice,
  diceEnOrden,
  hasta,
  hayBoton,
  junto,
  noDice,
  nombresEnOrden,
  tachados,
  TEXTO_009 as T,
  toqueSeco,
} from './tests/anular';
import { idDeVenta } from './tests/archivos';
import { DIA_MS, MINUTO, yaVendida } from './tests/hechas';
import { apagado } from './tests/sin-senal';
import {
  abrirInicio,
  arrancar,
  billete,
  boton,
  botones,
  cerrar,
  cobrando,
  confirmar,
  elegir,
  HOY,
  pulsar,
  seLee,
  venta,
  YAPE_PLIN,
} from './tests/pantallas';
import {
  CO_01,
  CO_01_COMPLETO,
  efectivo,
  GASEOSA,
  irA,
  LECHE,
  PAN,
  PAPA_3,
  pesa,
  TARJETA,
  TIENDA_POR_KILO,
  YAPE,
} from './tests/ventas';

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
});
afterEach(() => {
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const coOne = (hora = HOY) =>
  yaVendida(servidor, 1, 1700, CO_01_COMPLETO, { pago: efectivo(2000), hora });
const papa = (pago = efectivo(500), hora = HOY - 2 * MINUTO) =>
  yaVendida(servidor, 2, pago.medio === 'efectivo' ? 230 : 237, [['a', PAPA_3, pesa(677)]], {
    hora,
    pago,
  });
const anuladas = () => servidor.anulaciones().length;
const pedidos = () => servidor.de('anular_venta').length;
const stockVisto = (id: string) => verCatalogo().productos.find((p) => p.id === id)?.stock;
const preguntando = () => hayBoton('Sí, anular');
/** La pregunta a la vista y ya pasados sus primeros 600 ms. */
async function esperarPregunta() {
  await hasta(preguntando);
  await avanzar(700);
}
/** Lo que dice la pregunta, desde su título. */
const laPregunta = () => junto().slice(junto().indexOf(junto(T.titulo)));

async function enLaVenta(id: string, ahora = HOY) {
  const app = await abrirRuta(servidor, `/ventas/${id}`, ahora);
  await seLee('Cobraste');
  return app;
}
async function preguntar(id: string, ahora = HOY) {
  const app = await enLaVenta(id, ahora);
  await pulsar('Anular venta');
  await esperarPregunta();
  return app;
}
async function siAnular() {
  await pulsar('Sí, anular');
  await avanzar(500);
}

/** Vende CO-01 por unidad (S/ 15.00, paga con S/ 20) por las pantallas y queda en «Venta lista». */
async function enVentaLista() {
  const app = await abrirInicio(servidor, TIENDA_POR_KILO);
  await cobrando(...CO_01);
  await elegir(billete('S/ 20'));
  await confirmar();
  await avanzar(500);
  return app;
}

describe('CA-15 · los toques', () => {
  it('2 desde «Venta lista»: «Anular venta» y «Sí, anular»', async () => {
    const app = await enVentaLista();
    await pulsar('Anular venta'); // 1
    const id = servidor.ventas()[0]!.id;
    expect(app.getPathname()).toBe(`/ventas/${id}`);
    await esperarPregunta();
    expect(anuladas()).toBe(0);
    await pulsar('Sí, anular'); // 2
    await seLee('Venta anulada');
    expect(servidor.anulaciones()).toMatchObject([{ venta: id }]);
  });

  it('4 desde «Inicio»: «Última venta», la venta, «Anular venta» y «Sí, anular»', async () => {
    const app = await enVentaLista();
    await pulsar('Volver al inicio');
    await pulsar(/^Última venta/); // 1
    expect(app.getPathname()).toBe('/ventas');
    await pulsar(/Leche Gloria 400 g y 2 más/); // 2
    const id = servidor.ventas()[0]!.id;
    expect(app.getPathname()).toBe(`/ventas/${id}`);
    await pulsar('Anular venta'); // 3
    await esperarPregunta();
    await pulsar('Sí, anular'); // 4
    await seLee('Venta anulada');
    expect(anuladas()).toBe(1);
  });

  it('dos toques en «Última venta» abren «Ventas» una sola vez, y no anulan', async () => {
    const app = await enVentaLista();
    await pulsar('Volver al inicio');
    const tarjeta = await boton(/^Última venta/);
    await toqueSeco(tarjeta);
    await toqueSeco(tarjeta);
    await avanzar(1000);
    expect(app.getPathname()).toBe('/ventas');
    await pulsar('Volver');
    expect(app.getPathname()).toBe('/inicio');
    expect(pedidos()).toBe(0);
  });

  it.each([
    ['«Venta lista»', async () => void (await enVentaLista())],
    ['«Venta»', async () => void (await enLaVenta(coOne()))],
  ])('dos toques rápidos en «Anular venta» de %s no anulan', async (_, llegar) => {
    await llegar();
    const anular = await boton('Anular venta');
    await toqueSeco(anular);
    await toqueSeco(anular);
    await hasta(preguntando);
    await toqueSeco(await boton('Sí, anular'));
    await avanzar(1000);
    expect(pedidos()).toBe(0);
    expect(anuladas()).toBe(0);
    // Una sola pregunta.
    expect(botones('Sí, anular')).toHaveLength(1);
  });

  it('«Sí, anular» no responde en sus primeros 600 milisegundos', async () => {
    await enLaVenta(coOne());
    await fireEvent.press(await boton('Anular venta'));
    await hasta(preguntando);
    const si = () => boton('Sí, anular');
    await toqueSeco(await si());
    await avanzar(550);
    await toqueSeco(await si());
    await avanzar(10);
    expect(pedidos()).toBe(0);
    await avanzar(100);
    await toqueSeco(await si());
    await avanzar(500);
    expect(pedidos()).toBe(1);
    expect(anuladas()).toBe(1);
  });

  it('«No» queda abajo del todo, donde estaba «Anular venta», y «Sí, anular» encima', async () => {
    await enLaVenta(coOne());
    expect(nombresEnOrden().at(-1)).toBe('Anular venta');
    await pulsar('Anular venta');
    await esperarPregunta();
    expect(botones('Anular venta')).toEqual([]);
    expect(nombresEnOrden().slice(-2)).toEqual(['Sí, anular', 'No']);
  });
});

describe('CA-16 · la pregunta', () => {
  it('en efectivo y de hoy: S/ 2.30 y no 2.37, qué vuelve y que no se deshace', async () => {
    await preguntar(papa());
    diceEnOrden(
      T.titulo,
      'Devuelve S/ 2.30 en efectivo.',
      T.vuelven,
      T.noSeDeshace,
      'Sí, anular',
      'No',
    );
    expect(laPregunta()).not.toContain('2.37');
    noDice('Se restará', 'Se contó', 'Cuéntalo');
  });

  it('con Yape o Plin, S/ 2.37', async () => {
    await preguntar(papa(YAPE));
    dice('Devuelve S/ 2.37 con tu Yape o Plin. La app no lo hace sola.');
  });

  it('con tarjeta', async () => {
    await preguntar(papa(TARJETA));
    dice('Anula el cobro de S/ 2.37 en tu máquina de tarjetas. La app no lo hace sola.');
    expect(laPregunta()).not.toContain('Devuelve');
  });

  it('de ayer, con uno contado y otro que pasó a kilo: los avisos en su orden', async () => {
    const id = coOne(HOY - DIA_MS);
    servidor.otroCelularCuenta(LECHE.id, 20);
    servidor.otroCelular({ id: PAN.id, se_vende_por: 'kilo' });
    await preguntar(id);
    diceEnOrden(
      T.titulo,
      'Devuelve S/ 17.00 en efectivo.',
      T.vuelven,
      'Se contó Leche Gloria 400 g después de esta venta. Cuando anules, revisa cuánto queda.',
      'Pan francés no vuelve solo al stock. Cuéntalo después.',
      'Se restará de lo que vendiste ayer.',
      T.noSeDeshace,
    );
  });

  it.each([
    [Date.parse('2026-12-20T23:40:00Z'), 'Se restará de lo que vendiste el 20 de diciembre.'],
    [
      Date.parse('2025-12-20T23:40:00Z'),
      'Se restará de lo que vendiste el 20 de diciembre de 2025.',
    ],
  ])('de otro día dice cuál', async (hora, frase) => {
    await preguntar(coOne(hora));
    dice(frase);
  });

  it('solo «Otro monto»: no dice que vuelva nada', async () => {
    await preguntar(yaVendida(servidor, 1, 150, [['otro', 150]]));
    noDice(T.vuelven, 'al stock');
    dice('Devuelve S/ 1.50 con tu Yape o Plin.', T.noSeDeshace);
  });

  it('«No» la quita y no cambia nada; se puede volver a preguntar', async () => {
    const app = await preguntar(coOne());
    await pulsar('No');
    noDice(T.titulo);
    expect(botones('Sí, anular')).toEqual([]);
    expect(app.getPathname()).toBe(`/ventas/${idDeVenta(1)}`);
    await boton('Anular venta');
    expect(pedidos()).toBe(0);
    await pulsar('Anular venta');
    await esperarPregunta();
    await siAnular();
    expect(anuladas()).toBe(1);
  });

  it('el botón de atrás del celular tampoco cambia nada', async () => {
    const atras = teclaAtras();
    await preguntar(coOne());
    await atras();
    await avanzar(500);
    expect(botones('Sí, anular')).toEqual([]);
    expect(pedidos()).toBe(0);
    expect(anuladas()).toBe(0);
  });
});

describe('CA-17 · desde «Venta lista» con la venta en la cola', () => {
  async function confirmarSinRespuesta() {
    const app = await abrirInicio(servidor, TIENDA_POR_KILO);
    await cobrando(...CO_01);
    const soltar = servidor.retener('vender');
    await confirmar();
    await pulsar('Anular venta');
    return { app, soltar };
  }

  it('si entra antes de 3 segundos, pregunta', async () => {
    const { soltar } = await confirmarSinRespuesta();
    await avanzar(1500);
    expect(botones('Sí, anular')).toEqual([]);
    noDice(T.enCola);
    soltar('normal');
    await esperarPregunta();
    await siAnular();
    expect(anuladas()).toBe(1);
    expect(servidor.ventas()).toHaveLength(1);
  });

  it('si no entra, no pregunta ni pide anular, y dice qué hacer', async () => {
    await confirmarSinRespuesta();
    await avanzar(3200);
    await seLee('todavía no llegó');
    dice(T.enCola);
    expect(botones('Sí, anular')).toEqual([]);
    expect(botones('Anular venta')).toEqual([]);
    expect(pedidos()).toBe(0);
    await boton('Ver ventas por enviar');
  });
});

describe('CA-18 · «Venta lista» sin internet', () => {
  it('apagado, y dice que necesita internet; al volver la señal se enciende solo', async () => {
    const app = await abrirInicio(servidor, TIENDA_POR_KILO);
    await cobrando(...CO_01);
    servidor.cortado = true;
    await confirmar();
    // Pasados los 3 segundos de 08c, la app ya sabe que no salió.
    await avanzar(3500);
    expect(apagado('Anular venta')).toBe(true);
    // 012: la línea de abajo nombra también a WhatsApp.
    dice('WhatsApp y anular necesitan internet');
    await pulsar('Anular venta');
    expect(app.getPathname()).toBe('/venta-lista');
    servidor.cortado = false;
    await avanzar(31_000);
    expect(venta().porEnviar).toEqual([]);
    expect(apagado('Anular venta')).toBe(false);
    noDice('WhatsApp y anular necesitan internet');
  });

  it('con una no aceptada no sale «Anular venta»', async () => {
    await abrirInicio(servidor, TIENDA_POR_KILO);
    await cobrando(...CO_01);
    servidor.responder('vender', error(422, 'venta_invalida', MENSAJE.ventaInvalida));
    await confirmar();
    await seLee(MENSAJE.ventaInvalida);
    expect(botones('Anular venta')).toEqual([]);
  });
});

describe('CA-19 · mala señal', () => {
  it('sin respuesta, la pregunta sigue y lo dice; otro toque la deja anulada una vez', async () => {
    await preguntar(coOne());
    servidor.responder('anular_venta', 'se_pierde');
    await siAnular();
    await seLee('Toca «Sí, anular» otra vez');
    dice(T.sinRespuesta, T.titulo, 'Devuelve S/ 17.00 en efectivo.');
    noDice('Venta anulada');
    await siAnular();
    await seLee('Venta anulada');
    noDice(T.sinRespuesta);
    expect(anuladas()).toBe(1);
    expect(servidor.producto(LECHE.id).stock).toBe(24);
  });

  it('con el servidor ocupado dice su mensaje y la pregunta sigue', async () => {
    await preguntar(coOne());
    servidor.responder('anular_venta', error(503, 'no_disponible', MENSAJE.noDisponible));
    await siAnular();
    await seLee(MENSAJE.noDisponible);
    dice(T.titulo);
    await boton('Sí, anular');
    await boton('No');
  });

  it('mientras se envía dice «Anulando…», no se puede volver y no sale otro pedido', async () => {
    const atras = teclaAtras();
    const app = await preguntar(coOne());
    const soltar = servidor.retener('anular_venta');
    await pulsar('Sí, anular');
    await seLee('Anulando…');
    for (const nombre of ['Sí, anular', 'Anulando…', 'No', 'Volver']) {
      for (const elemento of botones(nombre)) await toqueSeco(elemento);
    }
    await atras();
    await avanzar(1000);
    expect(app.getPathname()).toBe(`/ventas/${idDeVenta(1)}`);
    dice('Anulando…');
    expect(pedidos()).toBe(1);
    soltar('normal');
    await avanzar(500);
    await seLee('Venta anulada');
    expect(anuladas()).toBe(1);
  });

  it('si la app muere en medio, al abrir esa venta dice que quedó anulada y cuánto devolver', async () => {
    const id = coOne();
    await preguntar(id);
    servidor.responder('anular_venta', 'se_pierde');
    await pulsar('Sí, anular');
    expect(anuladas()).toBe(1);
    await cerrar();
    await arrancar(HOY + 5 * MINUTO, `/ventas/${id}`);
    await avanzar(1000);
    await seLee('Cobraste');
    dice('Anulada hoy, 10:42 a. m.', 'Había que devolver S/ 17.00 en efectivo.');
    expect(botones('Anular venta')).toEqual([]);
    expect(anuladas()).toBe(1);
  });

  it('si el servidor dice que no existe: su mensaje y «Volver»', async () => {
    await preguntar(coOne());
    servidor.responder('anular_venta', error(404, 'venta_no_existe', MENSAJE.ventaNoExiste));
    await siAnular();
    await seLee(MENSAJE.ventaNoExiste);
    expect(botones('Volver').length).toBeGreaterThan(0);
    expect(botones('Sí, anular')).toEqual([]);
  });
});

describe('CA-20 · anulada', () => {
  it('dice «Venta anulada» y lo que hay que devolver; el stock sube ahí mismo', async () => {
    const id = coOne();
    await preguntar(id);
    expect([LECHE, GASEOSA, PAN].map((p) => stockVisto(p.id))).toEqual([23, 21, 41]);
    // Sin más bajadas: lo nuevo solo puede venir de la respuesta.
    servidor.responder('listar_productos', ...Array.from({ length: 5 }, () => 'sin_conexion' as const));
    await siAnular();
    await seLee('Venta anulada');
    expect([LECHE, GASEOSA, PAN].map((p) => stockVisto(p.id))).toEqual([24, 24, 46]);
    expect(stockVisto(PAPA_3.id)).toBe(3000);
    diceEnOrden('Venta anulada', 'Devuelve S/ 17.00 en efectivo.', 'Cobraste', 'S/ 17.00');
    expect(tachados('S/ 17.00')).toContain(true);
    noDice(T.titulo, 'Revisa cuánto queda', 'Cuéntalo');
    await boton('Listo');
    expect(botones('Anular venta')).toEqual([]);
    expect(botones('Sí, anular')).toEqual([]);
  });

  it('con lo que se contó y lo que no vuelve, lo dice al terminar', async () => {
    const id = coOne();
    servidor.otroCelularCuenta(LECHE.id, 20);
    servidor.otroCelular({ id: PAN.id, se_vende_por: 'kilo' });
    await preguntar(id);
    await siAnular();
    await seLee('Venta anulada');
    dice(
      'Revisa cuánto queda de Leche Gloria 400 g: se contó después de esta venta.',
      'Pan francés no vuelve solo al stock. Cuéntalo después.',
    );
  });

  it('desde «Ventas»: «Listo» vuelve a la lista, con la venta tachada y la suma menor', async () => {
    coOne();
    papa();
    const app = await abrirRuta(servidor, '/ventas');
    await seLee('2 ventas');
    await pulsar(/Papa amarilla/);
    await pulsar('Anular venta');
    await esperarPregunta();
    await siAnular();
    await pulsar('Listo');
    expect(app.getPathname()).toBe('/ventas');
    await seLee('1 venta');
    dice('Vendiste S/ 17.00 1 venta', '1 anulada de S/ 2.30, no suma', 'Anulada');
    await boton('Venta anulada, S/ 2.30, 10:40 a. m.');
  });

  it('desde «Ventas», el botón de atrás también vuelve a la lista', async () => {
    const atras = teclaAtras();
    coOne();
    const app = await abrirRuta(servidor, '/ventas');
    await seLee('1 venta');
    await pulsar(/Leche Gloria 400 g y 3 más/);
    await pulsar('Anular venta');
    await esperarPregunta();
    await siAnular();
    await atras();
    await avanzar(500);
    expect(app.getPathname()).toBe('/ventas');
  });

  it.each(['«Listo»', 'el botón de atrás'])(
    'desde «Venta lista», %s va a «Inicio» y no se vuelve a «Venta registrada»',
    async (como) => {
      const atras = teclaAtras();
      const app = await enVentaLista();
      await pulsar('Anular venta');
      await esperarPregunta();
      await siAnular();
      await seLee('Venta anulada');
      if (como === '«Listo»') await pulsar('Listo');
      else await atras();
      await avanzar(500);
      expect(app.getPathname()).toBe('/inicio');
      await atras();
      await avanzar(500);
      expect(app.getPathname()).toBe('/inicio');
      expect(screen.queryByText('Venta registrada')).toBeNull();
      // «Última venta» también lo dice.
      dice('Última venta', 'S/ 15.00', 'Anulada');
      noDice('Vuelto');
      expect(tachados('S/ 15.00')).toEqual([true]);
    },
  );
});

describe('CA-21 · ya la anuló otro', () => {
  it('no dice «Devuelve»: que ya estaba anulada y que se pregunte', async () => {
    const id = coOne();
    await preguntar(id);
    servidor.otroCelularAnula(id);
    await siAnular();
    await seLee(MENSAJE.ventaYaAnulada);
    await avanzar(1000);
    expect(botones('Sí, anular')).toEqual([]);
    expect(botones('Anular venta')).toEqual([]);
    noDice(T.titulo, 'Venta anulada');
    expect(junto()).not.toContain('DevuelveS/');
    expect(tachados('S/ 17.00')).toContain(true);
    dice('Anulada hoy', 'Había que devolver S/ 17.00 en efectivo.');
  });

  it('si ya lo estaba al abrirla, no hay qué anular', async () => {
    const id = coOne();
    servidor.otroCelularAnula(id);
    await enLaVenta(id);
    expect(botones('Anular venta')).toEqual([]);
  });

  it('con Yape, el 409 tampoco manda devolver', async () => {
    const app = await abrirInicio(servidor, TIENDA_POR_KILO);
    await cobrando(...CO_01);
    await elegir(YAPE_PLIN);
    await confirmar();
    await pulsar('Anular venta');
    await esperarPregunta();
    servidor.otroCelularAnula(servidor.ventas()[0]!.id);
    await siAnular();
    await seLee(MENSAJE.ventaYaAnulada);
    expect(junto()).not.toContain('DevuelveS/');
    expect(app.getPathname()).toBe(`/ventas/${servidor.ventas()[0]!.id}`);
  });
});
