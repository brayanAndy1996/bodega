// 29 «Registrar pago» (spec 011: CA-19 a CA-24 y CA-30; plan.md, «Pantallas»; contrato/valores.md,
// «Textos de «Registrar pago»»; docs/diseno 29). Las medidas están en `medidas-pagos.test.tsx`.
import { router } from 'expo-router';
import { act } from 'expo-router/testing-library';

import {
  avanzar,
  error,
  escrito,
  MENSAJE,
  prepararCelular,
  tocable,
} from '../acceso/tests/apoyo';
import { cerrarApp } from '../productos/tests/catalogo';
import { teclaAtras } from '../productos/tests/stock';
import { dice, diceEnOrden, noDice, toqueSeco } from '../ventas/tests/anular';
import {
  arrancar,
  boton,
  CON_TARJETA,
  EFECTIVO,
  elegir,
  fila,
  HOY,
  leido,
  marcada,
  opcion,
  pulsar,
  seLee,
  YAPE_PLIN,
} from '../ventas/tests/pantallas';
import { CO_01_COMPLETO, irA } from '../ventas/tests/ventas';
import { ANGEL, CARMEN, CLIENTES, idDeCliente, JULIO } from './tests/clientes';
import { fiadoTrabado, losPagos, unPago } from './tests/pagos';
import {
  abrirEn,
  fiar,
  hay,
  medidasDeSiempre,
  medioElegido,
  persona,
  sinInternetDesdeAyer,
  TEXTO_010,
} from './tests/pantallas';
import {
  ANOTAR,
  anotarDe,
  botonDePago,
  escribirMonto,
  pagando,
  pagosEn,
  rutaPagar,
  TEXTO_011 as T,
  TODO,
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

const CUENTA = `/cuenta/${CARMEN.id}`;
const pagos = (cliente = CARMEN) => pagosEn(servidor, cliente);
const pedidos = () => servidor.de('registrar_pago');
const deuda = (cliente = CARMEN) => servidor.cliente(cliente.id).deuda;
const nadaElegido = async () => {
  expect(await boton(T.elige)).toBeDisabled();
  expect(hay(ANOTAR)).toBe(0);
  noDice('Quedará', 'Redondeo');
};
/** Desde «Cuenta», con su cuenta a la vista. */
async function desdeSuCuenta(lista = CLIENTES, cliente = CARMEN) {
  const app = await abrirEn(servidor, `/cuenta/${cliente.id}`, lista);
  await pulsar('Registrar pago');
  await botonDePago();
  return app;
}

describe('CA-19 y CA-20 · elegir cuánto', () => {
  it('CA-19 · tres toques para el total: «Registrar pago», «Todo» y «Anotar pago de S/ 29.50»', async () => {
    const app = await abrirEn(servidor, CUENTA, [{ ...CARMEN, deuda: 2950 }]);
    await pulsar('Registrar pago'); // 1
    expect(app.getPathname()).toBe(rutaPagar(CARMEN));
    await pulsar(/^Todo: S\/\s29\.50$/); // 2
    expect(pedidos()).toEqual([]);
    await pulsar(anotarDe('29.50')); // 3
    await seLee('Pago anotado');
    expect(pagos()).toEqual([['efectivo', -2950]]);
    expect(deuda()).toBe(0);
  });

  it('CA-20 · al abrir: quién, cuánto debe, en efectivo y sin ningún monto elegido', async () => {
    await pagando(servidor, 2950);
    diceEnOrden(
      'Registrar pago',
      'Sra. Carmen',
      'Te debe',
      'S/ 29.50',
      '¿Cómo te paga?',
      'Efectivo',
      'Yape / Plin',
      'Tarjeta',
      '¿Cuánto te paga?',
      'Todo: S/ 29.50',
      T.parte,
      T.elige,
    );
    noDice('Fiado', 'Sin internet', T.paraAnotar);
    expect(medioElegido()).toEqual(['Efectivo']);
    expect(await escrito(T.parte)).toBeFalsy();
    expect(marcada(await opcion(TODO))).toBe(false);
    await nadaElegido();
    await toqueSeco(await botonDePago());
    await avanzar(500);
    expect(pedidos()).toEqual([]);
  });

  it('una parte: cuánto quedará, el monto en el botón y, al terminar, el nombre', async () => {
    await pagando(servidor, 2950);
    await escribirMonto('10.00');
    dice('Quedará debiendo S/ 19.50');
    noDice('Redondeo', T.enCero);
    await pulsar(anotarDe('10.00'));
    await seLee('Pago anotado');
    diceEnOrden(
      'Pago anotado',
      'Sra. Carmen te pagó',
      'S/ 10.00',
      'En efectivo',
      'S/ 10.00',
      'Ahora debe',
      'S/ 19.50',
      'Listo',
    );
    noDice('Redondeo', '¿Cuánto te paga?');
    expect(pagos()).toEqual([['efectivo', -1000]]);
    expect(deuda()).toBe(1950);
  });

  it('todo en efectivo, debiendo 8.57: el redondeo se lee antes y después', async () => {
    await pagando(servidor, 857);
    dice('Te debe S/ 8.57');
    await pulsar(/^Todo: S\/\s8\.50$/);
    expect(marcada(await opcion(TODO))).toBe(true);
    expect(fila('Redondeo', '− S/ 0.07')).toEqual(['Redondeo', '− S/ 0.07']);
    dice(T.enCero);
    noDice('Quedará debiendo');
    await pulsar(anotarDe('8.50'));
    await seLee('Pago anotado');
    diceEnOrden('S/ 8.50', 'En efectivo', 'S/ 8.50', 'Redondeo', '− S/ 0.07', T.yaNoDebe);
    noDice('Ahora debe', 'S/ 0.00');
    expect(deuda()).toBe(0);
  });

  it.each<[string, RegExp, string, string, string, number]>([
    ['Yape / Plin', YAPE_PLIN, 'yape_plin', '8.50', 'Quedará debiendo S/ 0.07', 7],
    ['Tarjeta', CON_TARJETA, 'tarjeta', '8.57', T.enCero, 0],
    ['Efectivo', EFECTIVO, 'efectivo', '8.40', 'Quedará debiendo S/ 0.17', 17],
  ])('una parte con %s: nunca se redondea', async (_, medio, viaja, monto, quedara, queda) => {
    await pagando(servidor, 857);
    await elegir(medio);
    await escribirMonto(monto);
    dice(quedara);
    noDice('Redondeo');
    await pulsar(anotarDe(monto));
    await seLee('Pago anotado');
    expect(pagos().map(([como]) => como)).toEqual([viaja]);
    expect(deuda()).toBe(queda);
  });

  it('tocar «Todo» borra lo escrito, y escribir quita «Todo»', async () => {
    await pagando(servidor, 2950);
    await escribirMonto('10.00');
    await pulsar(TODO);
    expect(await escrito(T.parte)).toBeFalsy();
    await boton(anotarDe('29.50'));
    dice(T.enCero);
    await escribirMonto('5');
    expect(marcada(await opcion(TODO))).toBe(false);
    await boton(anotarDe('5.00'));
    dice('Quedará debiendo S/ 24.50');
    await escribirMonto('');
    await nadaElegido();
  });

  it('cambiar de medio conserva lo escrito y rehace «Todo»', async () => {
    await pagando(servidor, 857);
    await escribirMonto('5.00');
    await elegir(YAPE_PLIN);
    expect(medioElegido()).toEqual(['Yape / Plin']);
    expect(await escrito(T.parte)).toBe('5.00');
    await boton(anotarDe('5.00'));
    await boton(/^Todo: S\/\s8\.57$/);
    await elegir(EFECTIVO);
    await pulsar(/^Todo: S\/\s8\.50$/);
    await elegir(CON_TARJETA);
    // Nunca se anotan los S/ 8.50 de efectivo como si fueran todo.
    await boton(/^Todo: S\/\s8\.57$/);
    expect(hay(anotarDe('8.50'))).toBe(0);
    noDice('Redondeo');
  });

  it('«Todo» ya tocado sigue elegido al cambiar de medio, y se rehace', async () => {
    await pagando(servidor, 857);
    await pulsar(TODO);
    await boton(anotarDe('8.50'));
    dice('Redondeo', '− S/ 0.07', T.enCero);
    await elegir(YAPE_PLIN);
    expect(marcada(await opcion(TODO))).toBe(true);
    await boton(anotarDe('8.57'));
    dice(T.enCero);
    noDice('Redondeo');
    await elegir(EFECTIVO);
    expect(marcada(await opcion(TODO))).toBe(true);
    await boton(anotarDe('8.50'));
    await elegir(CON_TARJETA);
    await pulsar(anotarDe('8.57'));
    await seLee('Pago anotado');
    dice(T.yaNoDebe);
    expect(pagos()).toEqual([['tarjeta', -857]]);
  });

  it('debiendo 0.07, «Todo» con Yape no pasa a cobrar nada en efectivo', async () => {
    await pagando(servidor, 7);
    await elegir(YAPE_PLIN);
    await pulsar(/^Todo: S\/\s0\.07$/);
    await boton(anotarDe('0.07'));
    await elegir(EFECTIVO);
    dice(T.noAlcanza);
    await nadaElegido();
    await toqueSeco(await botonDePago());
    await avanzar(500);
    expect(pedidos()).toEqual([]);
  });
});

describe('«Todo» no cambia bajo el dedo (valores.md, «En el celular»)', () => {
  it.each([
    ['le fían desde otro celular', () => servidor.otroCelularFia(CARMEN.id, 1700, HOY), '29.50', 2950],
    ['paga una parte en otro celular', () => servidor.otroCelularPaga(CARMEN.id, 1000, 'yape_plin', HOY), '2.50', 250],
  ] as const)('%s: se suelta, y se elige otra vez viendo el monto nuevo', async (_, pasa, soles, centimos) => {
    await pagando(servidor, 1250);
    await pulsar(TODO);
    await boton(anotarDe('12.50'));
    pasa();
    await avanzar(31_000);
    dice(`Te debe S/ ${soles}`);
    expect(marcada(await opcion(TODO))).toBe(false);
    await nadaElegido();
    // El toque que ya iba en camino no anota nada.
    await toqueSeco(await botonDePago());
    await avanzar(500);
    expect(pedidos()).toEqual([]);
    await pulsar(TODO);
    await pulsar(anotarDe(soles));
    await seLee('Pago anotado');
    expect(pagos().at(-1)).toEqual(['efectivo', -centimos]);
    expect(deuda()).toBe(0);
  });

  it('si la deuda vuelve a ser la de antes, tampoco se elige solo', async () => {
    await pagando(servidor, 1250);
    await pulsar(TODO);
    const pago = servidor.otroCelularPaga(CARMEN.id, 1000, 'efectivo', HOY);
    await avanzar(31_000);
    servidor.otroCelularAnulaPago(pago);
    await avanzar(31_000);
    dice('Te debe S/ 12.50');
    await nadaElegido();
  });

  it('una parte escrita sigue, y cuánto quedará se pone al día', async () => {
    await pagando(servidor, 1250);
    await escribirMonto('10.00');
    dice('Quedará debiendo S/ 2.50');
    servidor.otroCelularFia(CARMEN.id, 1700, HOY);
    await avanzar(31_000);
    expect(await escrito(T.parte)).toBe('10.00');
    await boton(anotarDe('10.00'));
    dice('Quedará debiendo S/ 19.50');
  });

  it('si otro celular ya le cobró todo, no queda nada que anotar', async () => {
    await pagando(servidor, 1250);
    await pulsar(TODO);
    servidor.otroCelularPaga(CARMEN.id, 1250, 'efectivo', HOY);
    await avanzar(31_000);
    dice('No te debe nada.');
    expect(hay(ANOTAR) + hay(TODO) + hay(T.elige)).toBe(0);
    await pulsar('Ver su cuenta');
    await seLee('No te debe nada.', 'Pagó en efectivo');
    expect(pedidos()).toEqual([]);
  });

  it('CA-24 · tocado «Todo», otro celular le cobró una parte: lo dice, se suelta y muestra lo que debe', async () => {
    await pagando(servidor, 1250);
    await pulsar(TODO);
    servidor.otroCelularPaga(CARMEN.id, 1000, 'yape_plin', HOY);
    await pulsar(anotarDe('12.50'));
    await seLee('Ahora debe menos que eso. Mira cuánto debe y anota el pago otra vez.');
    dice('Te debe S/ 2.50');
    await nadaElegido();
    await pulsar(/^Todo: S\/\s2\.50$/);
    await pulsar(anotarDe('2.50'));
    await seLee('Pago anotado');
    expect(pagos()).toEqual([['yape_plin', -1000], ['efectivo', -250]]);
  });
});

describe('CA-20 · lo que no se puede anotar', () => {
  it.each<[string, number, RegExp, string, string]>([
    [
      'de más en efectivo dice el vuelto',
      2250, EFECTIVO, '50',
      'Debe S/ 22.50. Si te dio S/ 50.00, dale S/ 27.50 de vuelto y toca «Todo».',
    ],
    [
      'el vuelto cuenta el redondeo',
      857, EFECTIVO, '10',
      'Debe S/ 8.57. Si te dio S/ 10.00, dale S/ 1.50 de vuelto y toca «Todo».',
    ],
    ['de más con Yape', 2250, YAPE_PLIN, '50', 'Debe S/ 22.50. No puedes anotar más que eso.'],
    ['de más con tarjeta', 2250, CON_TARJETA, '22.51', 'Debe S/ 22.50. No puedes anotar más que eso.'],
    ['céntimos sueltos en efectivo', 857, EFECTIVO, '8.57', MENSAJE.pagoInvalido],
    ['céntimos sueltos, aunque deba más', 2950, EFECTIVO, '5.05', MENSAJE.pagoInvalido],
  ])('%s', async (_, debe, medio, monto, aviso) => {
    await pagando(servidor, debe);
    await elegir(medio);
    await escribirMonto(monto);
    dice(aviso);
    await nadaElegido();
    await toqueSeco(await botonDePago());
    await avanzar(500);
    expect(pedidos()).toEqual([]);
    // Al corregirlo, el aviso se va.
    await escribirMonto('2.00');
    noDice(aviso);
    await boton(anotarDe('2.00'));
  });

  it('debiendo 0.07, en efectivo no hay cómo; con Yape sí', async () => {
    await pagando(servidor, 7);
    dice(T.noAlcanza);
    expect(hay(TODO)).toBe(0);
    await nadaElegido();
    await elegir(YAPE_PLIN);
    noDice('En efectivo no se puede');
    await pulsar(/^Todo: S\/\s0\.07$/);
    await pulsar(anotarDe('0.07'));
    await seLee('Pago anotado');
    dice(T.yaNoDebe);
    expect(pagos()).toEqual([['yape_plin', -7]]);
  });

  it('«0» no se anota', async () => {
    await pagando(servidor, 2250);
    await escribirMonto('0');
    await nadaElegido();
  });
});

describe('CA-21 · al terminar y al salir', () => {
  it.each(['«Listo»', 'el botón de atrás'])('%s vuelve a «Cuenta», y ahí no se vuelve a pagar', async (como) => {
    const atras = teclaAtras();
    const app = await abrirEn(servidor, '/fiados');
    await pulsar(persona('Sra. Carmen'));
    await pulsar('Registrar pago');
    await escribirMonto('10.00');
    await pulsar(anotarDe('10.00'));
    await seLee('Pago anotado');
    if (como === '«Listo»') await pulsar('Listo');
    else await atras();
    await avanzar(500);
    expect(app.getPathname()).toBe(CUENTA);
    await seLee('Te debe S/ 2.50');
    await atras();
    await avanzar(500);
    expect(app.getPathname()).toBe('/fiados');
    expect(pagos()).toHaveLength(1);
  });

  it('dos toques anotan uno, y mientras tanto dice «Anotando…»', async () => {
    await pagando(servidor, 2950);
    await escribirMonto('10.00');
    const soltar = servidor.retener('registrar_pago');
    const anotar = await boton(anotarDe('10.00'));
    await toqueSeco(anotar);
    await toqueSeco(anotar);
    await avanzar(300);
    dice(T.anotando);
    expect(await botonDePago()).toBeDisabled();
    await toqueSeco(await botonDePago());
    noDice('Pago anotado');
    soltar('normal');
    await seLee('Pago anotado');
    expect(pedidos()).toHaveLength(1);
    expect(pagos()).toHaveLength(1);
  });

  it.each(['sin_conexion', 'se_pierde'] as const)(
    'sin respuesta (%s) lo dice, lo escrito sigue y otro toque no lo anota dos veces',
    async (respuesta) => {
      await pagando(servidor, 2950);
      await escribirMonto('10.00');
      servidor.responder('registrar_pago', respuesta);
      await pulsar(anotarDe('10.00'));
      await seLee('Toca el botón otra vez');
      dice(T.sinRespuesta);
      noDice('Pago anotado');
      expect(await escrito(T.parte)).toBe('10.00');
      await pulsar(anotarDe('10.00'));
      await seLee('Pago anotado');
      dice('Ahora debe S/ 19.50');
      noDice(T.sinRespuesta);
      expect(pagos()).toEqual([['efectivo', -1000]]);
      const [uno, otro] = pedidos();
      expect([otro!.ruta, otro!.texto]).toEqual([uno!.ruta, uno!.texto]);
    },
  );

  it('al salir así, «Cuenta» lo dice y lleva a terminar ese mismo pago', async () => {
    const app = await desdeSuCuenta();
    await elegir(YAPE_PLIN);
    await escribirMonto('10.00');
    servidor.responder('registrar_pago', 'sin_conexion');
    await pulsar(anotarDe('10.00'));
    await seLee('Toca el botón otra vez');
    await pulsar('Volver');
    expect(app.getPathname()).toBe(CUENTA);
    diceEnOrden('Te debe S/ 12.50', T.enDuda, 'Movimientos');
    await pulsar(/^No sabemos si se anotó el pago de S\/\s10\.00/);
    expect(app.getPathname()).toBe(rutaPagar(CARMEN));
    expect(medioElegido()).toEqual(['Yape / Plin']);
    await pulsar(anotarDe('10.00'));
    await seLee('Pago anotado');
    const [uno, otro] = pedidos();
    expect([otro!.ruta, otro!.texto]).toEqual([uno!.ruta, uno!.texto]);
    expect(pagos()).toEqual([['yape_plin', -1000]]);
    await pulsar('Listo');
    await seLee('Te debe S/ 2.50');
    noDice('No sabemos');
  });

  it('«Registrar pago» también abre con el que quedó sin confirmar', async () => {
    await desdeSuCuenta();
    await escribirMonto('10.00');
    servidor.responder('registrar_pago', 'sin_conexion');
    await pulsar(anotarDe('10.00'));
    await pulsar('Volver');
    await pulsar('Registrar pago');
    await pulsar(anotarDe('10.00'));
    await seLee('Pago anotado');
    expect(new Set(pedidos().map((p) => p.ruta)).size).toBe(1);
    expect(pagos()).toHaveLength(1);
  });

  it('si sí se había anotado, «Cuenta» ya no pregunta', async () => {
    await desdeSuCuenta();
    await escribirMonto('10.00');
    servidor.responder('registrar_pago', 'se_pierde');
    await pulsar(anotarDe('10.00'));
    await pulsar('Volver');
    await seLee('Te debe S/ 2.50', 'Pagó en efectivo');
    noDice('No sabemos');
  });

  it('un pago en duda manda: con la deuda ya restada sigue encendido, sin hablar de vuelto', async () => {
    await pagando(servidor, 1250);
    await escribirMonto('10.00');
    servidor.responder('registrar_pago', 'se_pierde');
    await pulsar(anotarDe('10.00'));
    await avanzar(31_000);
    // La bajada ya trajo la deuda con ese pago restado.
    dice('Te debe S/ 2.50');
    noDice('de vuelto', 'No puedes anotar', MENSAJE.pagoInvalido, 'Pago anotado');
    expect(await boton(anotarDe('10.00'))).toBeEnabled();
    await pulsar(anotarDe('10.00'));
    await seLee('Pago anotado');
    dice('Ahora debe S/ 2.50');
    expect(pagos()).toEqual([['efectivo', -1000]]);
    expect(new Set(pedidos().map((p) => p.ruta)).size).toBe(1);
    expect(deuda()).toBe(250);
  });

  it('lo mismo si se pagó todo y ya no debe nada', async () => {
    await pagando(servidor, 857);
    await pulsar(TODO);
    servidor.responder('registrar_pago', 'se_pierde');
    await pulsar(anotarDe('8.50'));
    await avanzar(31_000);
    noDice('de vuelto', 'Pago anotado');
    await pulsar(anotarDe('8.50'));
    await seLee('Pago anotado');
    dice(T.yaNoDebe);
    expect(pagos()).toEqual([['efectivo', -850]]);
  });

  it('dos toques en «Registrar pago» de «Cuenta» abren una sola pantalla', async () => {
    const app = await abrirEn(servidor, '/fiados');
    await pulsar(persona('Sra. Carmen'));
    const registrar = await boton('Registrar pago');
    await toqueSeco(registrar);
    await toqueSeco(registrar);
    await avanzar(500);
    expect(app.getPathname()).toBe(rutaPagar(CARMEN));
    await pulsar('Volver');
    expect(app.getPathname()).toBe(CUENTA);
    // Y después se puede abrir otra vez.
    await pulsar('Registrar pago');
    expect(app.getPathname()).toBe(rutaPagar(CARMEN));
  });

  it('al volver a la pantalla mira otra vez si hay uno en duda', async () => {
    const app = await pagando(servidor, 1250);
    await act(() => router.push('/fiados'));
    await avanzar(500);
    // Mientras tanto, desde otra parte de la app, un pago queda sin respuesta.
    const enDuda = unPago(7, CARMEN, 1000, 'yape_plin');
    servidor.responder('registrar_pago', 'sin_conexion');
    await act(() => void losPagos().anotarPago(enDuda));
    await avanzar(300);
    await act(() => router.back());
    await avanzar(500);
    expect(app.getPathname()).toBe(rutaPagar(CARMEN));
    expect(medioElegido()).toEqual(['Yape / Plin']);
    await pulsar(anotarDe('10.00'));
    await seLee('Pago anotado');
    expect(pedidos().map((p) => p.ruta.endsWith(enDuda.id))).toEqual([true, true]);
    expect(pagos()).toEqual([['yape_plin', -1000]]);
  });

  it('otro pago después lleva otro identificador', async () => {
    const cincoSoles = async () => {
      await escribirMonto('5.00');
      await pulsar(anotarDe('5.00'));
      await seLee('Pago anotado');
    };
    await desdeSuCuenta();
    await cincoSoles();
    dice('Ahora debe S/ 7.50');
    await pulsar('Listo');
    await pulsar('Registrar pago');
    await nadaElegido();
    await cincoSoles();
    dice('Ahora debe S/ 2.50');
    expect(pagos()).toHaveLength(2);
    expect(new Set(pedidos().map((p) => p.ruta)).size).toBe(2);
  });
});

describe('lo que contesta el servidor', () => {

  it('CA-24 · otro celular ya le cobró: lo dice, y la deuda se pone al día sin bajar nada', async () => {
    await pagando(servidor, 1250);
    await escribirMonto('10.00');
    servidor.retener('listar_clientes');
    servidor.otroCelularPaga(CARMEN.id, 1000);
    await pulsar(anotarDe('10.00'));
    await seLee('Ahora debe menos que eso');
    dice(MENSAJE.pagoMayorQueLaDeuda, 'Te debe S/ 2.50', 'Todo: S/ 2.50');
    noDice('Pago anotado');
    expect(pagos()).toHaveLength(1);
  });

  it('otro celular ya le cobró todo: también dice que este pago no se anotó', async () => {
    await pagando(servidor, 1250);
    await pulsar(TODO);
    servidor.otroCelularPaga(CARMEN.id, 1250);
    await pulsar(anotarDe('12.50'));
    await seLee('No te debe nada.');
    // Sin el mensaje, quien acaba de recibir el dinero cree que quedó anotado.
    dice(MENSAJE.pagoMayorQueLaDeuda);
    noDice('Pago anotado');
    expect(pagos()).toHaveLength(1);
  });

  it('si se cambió el monto tras perder la respuesta, dice que el primero sí se anotó', async () => {
    const app = await pagando(servidor, 1250);
    await escribirMonto('10.00');
    servidor.responder('registrar_pago', 'se_pierde');
    await pulsar(anotarDe('10.00'));
    await escribirMonto('2.00');
    await pulsar(anotarDe('2.00'));
    await seLee('sí se anotó');
    dice(MENSAJE.pagoYaGuardado, 'Te debe S/ 2.50');
    noDice('Pago anotado');
    expect(pagos()).toEqual([['efectivo', -1000]]);
    await pulsar(TEXTO_010.verCuenta);
    expect(app.getPathname()).toBe(CUENTA);
    await seLee('Te debe S/ 2.50', 'Pagó en efectivo');
    // El siguiente ya es otro pago.
    await pulsar('Registrar pago');
    await escribirMonto('2.00');
    await pulsar(anotarDe('2.00'));
    await seLee('Pago anotado');
    expect(deuda()).toBe(50);
  });

  it('si lo anularon en medio, lo dice y no lo da por anotado', async () => {
    await pagando(servidor, 1250);
    await escribirMonto('10.00');
    servidor.responder('registrar_pago', 'se_pierde');
    await pulsar(anotarDe('10.00'));
    const pago = servidor.cuentas(CARMEN.id).find((m) => m.tipo === 'pago')!.id;
    servidor.otroCelularAnulaPago(pago);
    await pulsar(anotarDe('10.00'));
    await seLee('después se anuló');
    dice(T.yaAnulado);
    noDice('Pago anotado', 'te pagó');
    expect(deuda()).toBe(1250);
  });

  it.each([
    [404, 'cliente_no_existe', MENSAJE.clienteNoExiste],
    [503, 'no_disponible', MENSAJE.noDisponible],
  ])('%i: su mensaje, y no lo da por anotado', async (status, codigo, mensaje) => {
    await pagando(servidor, 1250);
    await escribirMonto('10.00');
    servidor.responder('registrar_pago', error(status, codigo, mensaje));
    await pulsar(anotarDe('10.00'));
    await seLee(mensaje);
    noDice('Pago anotado');
    expect(pagos()).toEqual([]);
  });
});

describe('CA-22 · con un fiado suyo por enviar', () => {
  const llevarse = (cliente = CARMEN) => () => fiar(cliente, ...CO_01_COMPLETO);

  it('primero lo envía, y entonces «Todo» lo cuenta', async () => {
    await abrirEn(servidor, CUENTA);
    servidor.responder('vender', error(503, 'no_disponible', MENSAJE.noDisponible));
    await llevarse()();
    expect(deuda()).toBe(1250);
    await pulsar('Registrar pago');
    await boton(/^Todo: S\/\s29\.50$/);
    expect(deuda()).toBe(2950);
    noDice('Falta enviar');
    await pulsar(TODO);
    dice(T.enCero);
  });

  it('si no entra, se puede pagar hasta lo que sabe el servidor; queda debiendo lo demás', async () => {
    await abrirEn(servidor, CUENTA);
    await fiadoTrabado(servidor, llevarse());
    await pulsar('Registrar pago');
    await avanzar(3100);
    dice('Te debe S/ 29.50', T.faltaParte);
    await pulsar(/^Todo: S\/\s12\.50$/);
    // Son los S/ 17.00 que faltan enviar.
    dice('Quedará debiendo S/ 17.00');
    noDice(T.enCero);
    await escribirMonto('12.60');
    await nadaElegido();
    await pulsar(TODO);
    await pulsar(anotarDe('12.50'));
    await seLee('Pago anotado');
    dice('Ahora debe S/ 17.00');
    noDice(T.yaNoDebe);
    expect(pagos()).toEqual([['efectivo', -1250]]);
  });

  it.each(['20.00', '50.00'])('escribir %s de más no habla de vuelto: debe más de lo que el servidor sabe', async (monto) => {
    await abrirEn(servidor, CUENTA);
    await fiadoTrabado(servidor, llevarse());
    await pulsar('Registrar pago');
    await avanzar(3100);
    await escribirMonto(monto);
    dice(T.faltaParte);
    noDice('vuelto', 'Si te dio', 'Debe S/ 12.50');
    await nadaElegido();
    await toqueSeco(await botonDePago());
    await avanzar(500);
    expect(pedidos()).toEqual([]);
  });

  it('sin nada por enviar, escribir de más dice el vuelto de siempre', async () => {
    await pagando(servidor, 1250);
    await escribirMonto('20.00');
    dice('Debe S/ 12.50. Si te dio S/ 20.00, dale S/ 7.50 de vuelto y toca «Todo».');
    noDice('Falta enviar');
    await nadaElegido();
  });

  it('si nadie contesta, espera 3 segundos y no más; al entrar, el aviso se va solo', async () => {
    await abrirEn(servidor, CUENTA);
    const soltar = servidor.retener('vender');
    await llevarse()();
    await pulsar('Registrar pago');
    noDice('Todo: S/ 29.50');
    await avanzar(3000);
    dice(T.faltaParte);
    await boton(/^Todo: S\/\s12\.50$/);
    soltar('normal');
    await avanzar(31_000);
    expect(deuda()).toBe(2950);
    noDice('Falta enviar');
    await boton(/^Todo: S\/\s29\.50$/);
  });

  it('si falta enviar todo, lo dice y no hay qué anotar', async () => {
    await abrirEn(servidor, `/cuenta/${ANGEL.id}`);
    await fiadoTrabado(servidor, llevarse(ANGEL));
    await pulsar('Registrar pago');
    await avanzar(3100);
    dice(T.faltaTodo);
    noDice('Por ahora puedes', 'S/ 0.00');
    expect(hay(TODO) + hay(ANOTAR)).toBe(0);
    expect(await botonDePago()).toBeDisabled();
  });
});

describe('CA-23 · sin internet', () => {
  it('lo dice y se apaga; lo escrito sigue, y se enciende solo', async () => {
    await pagando(servidor, 2950);
    await escribirMonto('10.00');
    servidor.cortado = true;
    await avanzar(31_000);
    dice(T.paraAnotar);
    expect(await botonDePago()).toBeDisabled();
    await toqueSeco(await botonDePago());
    await avanzar(300);
    expect(pedidos()).toEqual([]);
    expect(await escrito(T.parte)).toBe('10.00');
    servidor.cortado = false;
    await avanzar(31_000);
    noDice(T.paraAnotar);
    expect(await escrito(T.parte)).toBe('10.00');
    expect(await boton(anotarDe('10.00'))).toBeEnabled();
  });

  it('abierta sin internet también lo dice', async () => {
    await sinInternetDesdeAyer(servidor, { ruta: rutaPagar(CARMEN) });
    await seLee('Sra. Carmen');
    dice('S/ 12.50', T.paraAnotar);
    expect(await botonDePago()).toBeDisabled();
  });
});

describe('CA-24 · la deuda cambia en ese instante', () => {
  it('en «Cuenta» y en «Fiados», sin ninguna bajada', async () => {
    await abrirEn(servidor, '/fiados');
    dice('S/ 29.20');
    // Desde aquí, ninguna bajada de clientes contesta.
    servidor.retener('listar_clientes');
    await pulsar(persona('Sra. Carmen'));
    await pulsar('Registrar pago');
    await escribirMonto('10.00');
    await pulsar(anotarDe('10.00'));
    await seLee('Pago anotado');
    await pulsar('Listo');
    dice('Te debe S/ 2.50');
    await pulsar('Volver');
    dice('S/ 19.20');
    await boton(/^Sra\. Carmen,.*S\/\s2\.50/);
  });

  it('con otro fiado suyo trabado, y no salta mientras se mira', async () => {
    await abrirEn(servidor, CUENTA);
    await fiadoTrabado(servidor, () => fiar(CARMEN, ...CO_01_COMPLETO));
    await pulsar('Registrar pago');
    await avanzar(3100);
    await escribirMonto('10.00');
    await pulsar(anotarDe('10.00'));
    await seLee('Pago anotado');
    dice('Ahora debe S/ 19.50');
    servidor.trabadas.clear();
    await avanzar(95_000);
    dice('Ahora debe S/ 19.50');
    await pulsar('Listo');
    dice('Te debe S/ 19.50');
  });
});

describe('CA-30 · un enlace a «Registrar pago»', () => {
  const CONSULTA =
    'monto=646&pago=00000000-0000-4000-9000-000000000001&medio=tarjeta&todo=1&anotar=si&nombre=MarcaAjena&deuda=64646&id=MarcaAjena&estado=anotado';
  const nadaPaso = () => {
    expect(leido()).not.toMatch(/MarcaAjena|646|6\.46/);
    for (const que of ['registrar_pago', 'anular_pago', 'vender'] as const) {
      expect(servidor.de(que)).toEqual([]);
    }
  };

  it('no llena ni anota nada: abre como si se hubiera tocado el botón', async () => {
    await abrirEn(servidor, `${rutaPagar(CARMEN)}?${CONSULTA}`);
    await seLee('Sra. Carmen', 'S/ 12.50');
    expect(await escrito(T.parte)).toBeFalsy();
    expect(medioElegido()).toEqual(['Efectivo']);
    await nadaElegido();
    await avanzar(5000);
    nadaPaso();
    noDice('Pago anotado');
  });

  it('con el identificador en mayúsculas funciona igual', async () => {
    await abrirEn(servidor, `/pagar/${CARMEN.id.toUpperCase()}`);
    await seLee('Sra. Carmen');
    await fiadoTrabado(servidor, () => fiar(CARMEN, ...CO_01_COMPLETO));
    dice(T.faltaParte);
    await escribirMonto('10.00');
    servidor.responder('registrar_pago', 'se_pierde');
    await pulsar(anotarDe('10.00'));
    await seLee('Toca el botón otra vez');
    // Queda en duda para esa persona, venga de donde venga el enlace.
    expect(losPagos().pagoEnDuda(CARMEN.id)).toMatchObject({ cliente: CARMEN.id, monto: 1000 });
    await pulsar(anotarDe('10.00'));
    await seLee('Pago anotado');
    dice('Ahora debe S/ 19.50');
    expect(pagos()).toEqual([['efectivo', -1000]]);
  });

  it.each([idDeCliente(99), 'MarcaAjena'])('de alguien que no es de la bodega (%s)', async (id) => {
    await abrirEn(servidor, `/pagar/${id}?${CONSULTA}`);
    await seLee(TEXTO_010.noExiste);
    noDice('¿Cuánto te paga?', 'Te debe');
    expect(hay(ANOTAR) + hay(T.elige) + hay(TODO)).toBe(0);
    nadaPaso();
    await boton('Volver');
  });

  it.each([
    ['no debe nada', 0],
    ['tiene a favor', -1000],
  ])('de quien %s: no hay qué anotar', async (_, debe) => {
    servidor.clientes = [{ ...CARMEN, deuda: debe }, JULIO];
    await abrirEn(servidor, `${rutaPagar(CARMEN)}?${CONSULTA}`);
    await seLee('Sra. Carmen');
    expect(hay(ANOTAR) + hay(TODO)).toBe(0);
    noDice('Todo: S/', '-10.00', '−10.00', T.faltaTodo);
    nadaPaso();
  });

  it('sin sesión, a la bienvenida y sin pedir nada', async () => {
    const app = await arrancar(HOY, `${rutaPagar(CARMEN)}?${CONSULTA}`);
    await avanzar(1000);
    await tocable('Empezar');
    expect(app.getPathname()).toBe('/');
    expect(servidor.pedidos).toEqual([]);
  });
});
