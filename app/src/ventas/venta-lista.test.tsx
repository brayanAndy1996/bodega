// 08b Venta lista (spec 006, CA-25 y CA-28; plan.md, «Pantallas»; valores.md, «Envío»).
import { screen } from 'expo-router/testing-library';

import { avanzar, error, MENSAJE, prepararCelular, tocable } from '../acceso/tests/apoyo';
import { camaraEncendida } from '../productos/tests/pantallas';
import { teclaAtras } from '../productos/tests/stock';
import { HORAS } from '../tests/valores-venta';
import {
  abrirInicio,
  billete,
  botones,
  CARAMELO,
  cerrar,
  arrancar,
  cobrando,
  CON_TARJETA,
  confirmar,
  elegir,
  fila,
  leido,
  pulsar,
  seLee,
  venta,
  vender,
  YAPE_PLIN,
} from './tests/pantallas';
import { AVISO_YA_ESTABAN, TEXTO_014 } from './tests/marcadas';
import { CO_01, PAN, TIENDA, VELA } from './tests/ventas';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  servidor = prepararCelular();
});
afterEach(() => {
  expect(servidor.violaciones).toEqual([]);
  jest.restoreAllMocks();
});

// 007, CA-8: además dice que se envía con la app abierta.
const GUARDADA =
  'Guardada en tu celular. Se enviará sola cuando haya internet y la app esté abierta.';
const RECHAZADA = 'El servidor no aceptó esta venta. Anótala aparte.';
const LISTA = [...TIENDA, CARAMELO];

async function hastaCobrar(...que: Parameters<typeof vender>) {
  const app = await abrirInicio(servidor, LISTA);
  await cobrando(...(que.length ? que : CO_01));
  return app;
}

const esLaFila = (...valores: string[]) => expect(fila(...valores)).toEqual(valores);

describe('08b · lo que se ve', () => {
  it('en efectivo con vuelto', async () => {
    const app = await hastaCobrar();
    await elegir(billete('S/ 20'));
    await confirmar();
    expect(app.getPathname()).toBe('/venta-lista');
    await seLee('Venta registrada', 'Dale de vuelto S/ 5.00');
    esLaFila('3 productos', 'S/ 15.00');
    esLaFila('Pagó en efectivo', 'S/ 20.00');
    esLaFila('Hora', '10:42 a. m.');
    expect(leido()).not.toMatch(/Redondeo|Cobraste/);
    expect(screen.queryByText(GUARDADA)).toBeNull();
    await tocable('Nueva venta');
    await tocable('Volver al inicio');
    // 009, CA-15: desde aquí se anula lo recién cobrado.
    await tocable('Anular venta');
    // 012, CA-1: ahora sí se ofrece mandar el detalle.
    await tocable('Enviar detalle por WhatsApp');
    expect(botones(/Volver|Nueva|Inicio|Anular|WhatsApp/i)).toHaveLength(4);
  });

  it('justo, «Sin vuelto», y un producto en singular', async () => {
    await hastaCobrar([VELA, 3]);
    await confirmar();
    await seLee('Sin vuelto');
    expect(leido()).not.toContain('Dale de vuelto');
    esLaFila('1 producto', 'S/ 3.00');
  });

  it.each([
    [YAPE_PLIN, 'Pagó con Yape o Plin'],
    [CON_TARJETA, 'Pagó con tarjeta'],
  ])('con %s: «Cobraste» y cómo pagó', async (medio, filaDePago) => {
    await hastaCobrar();
    await elegir(medio);
    await confirmar();
    await seLee('Cobraste S/ 15.00', filaDePago);
    expect(leido()).not.toMatch(/vuelto|efectivo/i);
  });

  it('con redondeo', async () => {
    await hastaCobrar([CARAMELO, 1]);
    await elegir(billete('S/ 5'));
    await confirmar();
    await seLee('Dale de vuelto S/ 2.70');
    esLaFila('1 producto', 'S/ 2.37');
    esLaFila('Redondeo', '− S/ 0.07');
    esLaFila('Cobraste', 'S/ 2.30');
    esLaFila('Pagó en efectivo', 'S/ 5.00');
  });

  it.each(HORAS)('a las %s la hora es «%s» en Lima', async (instante, hora) => {
    await abrirInicio(servidor, LISTA, Date.parse(instante));
    await cobrando([VELA, 1]);
    await confirmar();
    esLaFila('Hora', hora);
  });
});

describe('08b · salir de ella', () => {
  it('«Nueva venta» abre la cámara, y desde ella no se vuelve a la venta cobrada', async () => {
    const app = await hastaCobrar();
    await confirmar();
    await pulsar('Nueva venta');
    expect(app.getPathname()).toBe('/escanear');
    expect(camaraEncendida()).toBe(true);
    await pulsar('Volver');
    expect(app.getPathname()).toBe('/inicio');
  });

  it('«Volver al inicio»', async () => {
    const app = await hastaCobrar();
    await confirmar();
    await pulsar('Volver al inicio');
    expect(app.getPathname()).toBe('/inicio');
    expect(botones(/^Ver venta(?!s)/)).toEqual([]);
  });

  it('el botón de atrás del celular hace lo mismo', async () => {
    const atras = teclaAtras();
    const app = await hastaCobrar();
    await confirmar();
    await atras();
    expect(app.getPathname()).toBe('/inicio');
  });
});

describe('CA-25 · sin internet o sin respuesta', () => {
  it('sin internet sale igual, con el vuelto, y lo dice', async () => {
    await hastaCobrar();
    await elegir(billete('S/ 20'));
    servidor.cortado = true;
    await confirmar();
    await seLee('Dale de vuelto S/ 5.00', GUARDADA);
    expect(venta().porEnviar).toHaveLength(1);
  });

  it('si no llega la respuesta, lo dice a los 3 segundos, no antes; al llegar, se quita', async () => {
    await hastaCobrar();
    const soltar = servidor.retener('vender');
    await confirmar();
    await avanzar(2000);
    expect(screen.queryByText(GUARDADA)).toBeNull();
    await avanzar(1200);
    await seLee(GUARDADA, 'Venta registrada');
    soltar('normal');
    await avanzar(500);
    expect(screen.queryByText(GUARDADA)).toBeNull();
    expect(venta().porEnviar).toEqual([]);
  });

  it('si la respuesta llega antes, nunca se dice', async () => {
    await hastaCobrar();
    await confirmar();
    await avanzar(5000);
    expect(screen.queryByText(GUARDADA)).toBeNull();
  });

  it.each([
    ['sin red', 'sin_conexion' as const],
    ['503', error(503, 'no_disponible', MENSAJE.noDisponible)],
    ['se pierde', 'se_pierde' as const],
  ])('si falla (%s), lo dice sin esperar los 3 segundos', async (_, respuesta) => {
    await hastaCobrar();
    // Varias veces: al bajar la lista la app puede probar otra vez, y también falla.
    servidor.responder('vender', ...Array.from({ length: 5 }, () => respuesta));
    await confirmar();
    await seLee(GUARDADA);
  });

  it('se envía sola al volver la señal con la app abierta', async () => {
    await hastaCobrar([PAN, 2]);
    servidor.cortado = true;
    await confirmar();
    servidor.cortado = false;
    await avanzar(31_000);
    expect(servidor.ventas()).toHaveLength(1);
    expect(screen.queryByText(GUARDADA)).toBeNull();
  });

  it('o al abrirla', async () => {
    await hastaCobrar([PAN, 2]);
    servidor.cortado = true;
    await confirmar();
    await cerrar();
    servidor.cortado = false;
    await arrancar();
    await avanzar(500);
    expect(servidor.ventas()).toHaveLength(1);
    expect(venta().porEnviar).toEqual([]);
  });
});

describe('CA-28 · no aceptada', () => {
  it.each([
    [404, 'producto_no_existe', MENSAJE.productoNoExiste],
    [422, 'venta_invalida', MENSAJE.ventaInvalida],
  ])('con %i dice qué hacer y el mensaje del servidor', async (status, codigo, mensaje) => {
    await hastaCobrar();
    servidor.responder('vender', error(status, codigo, mensaje));
    await confirmar();
    await seLee(RECHAZADA, mensaje);
    expect(screen.queryByText(GUARDADA)).toBeNull();
    expect(venta().noAceptadas).toHaveLength(1);
  });

  // 014, CA-24: esa sí está en las cuentas.
  it('con 409 dice que ya estaba y cuál vale, no «Anótala aparte»; y desde «Inicio» se llega', async () => {
    const app = await hastaCobrar();
    servidor.responder('vender', error(409, 'venta_ya_guardada', MENSAJE.ventaYaGuardada));
    await confirmar();
    await seLee(TEXTO_014.yaEstaba);
    expect(leido()).not.toMatch(/Anótala|no aceptó|Vale la primera/);
    expect(screen.queryByText(GUARDADA)).toBeNull();
    expect(venta().noAceptadas).toMatchObject([{ enCuentas: true }]);
    await pulsar('Volver al inicio');
    await seLee(TEXTO_014.unaYaEstaba);
    await pulsar(AVISO_YA_ESTABAN);
    expect(app.getPathname()).toBe('/por-enviar');
    await seLee(TEXTO_014.yaEstaba);
  });

  it('el aviso de una no sale en la venta siguiente', async () => {
    await hastaCobrar([VELA, 1]);
    servidor.responder('vender', error(422, 'venta_invalida', MENSAJE.ventaInvalida));
    await confirmar();
    await pulsar('Volver al inicio');
    await cobrando([PAN, 1]);
    await confirmar();
    expect(screen.queryByText(RECHAZADA)).toBeNull();
    expect(screen.queryByText(MENSAJE.ventaInvalida)).toBeNull();
  });
});
