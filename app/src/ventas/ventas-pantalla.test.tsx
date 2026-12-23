// 25 «Ventas» (spec 009: CA-5, CA-18, CA-20, CA-22 y CA-23; plan.md, «Pantallas»; valores.md,
// «La lista», «Mensajes» y «En el celular»; docs/diseno 25). Cómo trae las páginas y descarta lo
// que llega tarde lo prueba `ventas-del-dia.test.ts`.
import { screen } from 'expo-router/testing-library';

import {
  avanzar,
  nombresTocables,
  prepararCelular,
  volverDelFondo,
} from '../acceso/tests/apoyo';
import { escapar } from '../productos/tests/pantallas';
import { nombreLeido, textos } from '../productos/tests/stock';
import {
  abrirRuta,
  alFondo,
  dice,
  diceEnOrden,
  girando,
  junto,
  noDice,
  tachados,
  TEXTO_009 as T,
} from './tests/anular';
import { escribirVentasDeLa006, idDeVenta, ventaGuardada } from './tests/archivos';
import { DIA_MS, MINUTO, muchasVentas, yaVendida } from './tests/hechas';
import { apagado } from './tests/sin-senal';
import { boton, botones, fila, HOY, leido, pulsar, seLee } from './tests/pantallas';
import {
  CO_01_COMPLETO,
  efectivo,
  GASEOSA,
  irA,
  LECHE,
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

const ANTERIOR = 'Día anterior con ventas';
const SIGUIENTE = 'Día siguiente';
const abrir = () => abrirRuta(servidor, '/ventas');
const nombres = (que: RegExp) => botones(que).map(nombreLeido);

/** CA-5: CO-01 (17.00), 677 g de papa en efectivo (2.30) y «Otro monto» con Yape (1.50). */
function lasTresDeHoy() {
  yaVendida(servidor, 1, 150, [['otro', 150]], { hora: HOY - 11 * MINUTO, pago: YAPE });
  yaVendida(servidor, 2, 230, [['a', PAPA_3, pesa(677)]], {
    hora: HOY - 2 * MINUTO,
    pago: efectivo(500),
  });
  yaVendida(servidor, 3, 1700, CO_01_COMPLETO, { hora: HOY, pago: efectivo(2000) });
}

/** Dos de hoy y una de cada uno de esos días. */
function enVariosDias() {
  yaVendida(servidor, 10, 800, [['otro', 800]], { hora: Date.parse('2025-12-20T23:40:00Z') });
  yaVendida(servidor, 11, 700, [['otro', 700]], { hora: HOY - 2 * DIA_MS });
  yaVendida(servidor, 12, 600, [['otro', 600]], { hora: HOY - DIA_MS });
  yaVendida(servidor, 13, 500, [['otro', 500]], { hora: HOY - MINUTO });
}

describe('CA-5 y CA-22 · hoy', () => {
  it('«Volver», «Ventas», el día, la suma y las filas de la más nueva a la más antigua', async () => {
    lasTresDeHoy();
    await abrir();
    await seLee('Vendiste');
    await boton('Volver');
    expect(textos()).toEqual(expect.arrayContaining(['Ventas', 'Hoy']));
    dice('Vendiste S/ 20.80 3 ventas');
    noDice('anulada', 'Anulada', 'enviar');
    diceEnOrden(
      'Leche Gloria 400 g y 3 más',
      '10:42 a. m. · Efectivo',
      'S/ 17.00',
      'Papa amarilla',
      '10:40 a. m. · Efectivo',
      'S/ 2.30',
      'Otro monto',
      '10:31 a. m. · Yape / Plin',
      'S/ 1.50',
    );
    expect(nombres(/Leche Gloria 400 g y 3 más/)).toHaveLength(1);
    expect(nombres(/Papa amarilla/)[0]).toContain('2.30');
    // «Leche Gloria 400 g y 3 más» va en un renglón que se corta.
    expect(screen.getByText('Leche Gloria 400 g y 3 más').props.numberOfLines).toBe(1);
  });

  it('con tarjeta dice «Tarjeta», y una venta marcada se ve como las demás', async () => {
    yaVendida(servidor, 1, 450, [[LECHE, 1]], { pago: TARJETA });
    // El celular declaró 9.99: el servidor la marca y vale lo suyo, 4.50.
    yaVendida(servidor, 2, 999, [[LECHE, 1]], { hora: HOY - MINUTO });
    await abrir();
    await seLee('2 ventas');
    dice('S/ 9.00', '10:42 a. m. · Tarjeta', '10:41 a. m. · Yape / Plin');
    noDice('9.99', 'marcada', 'revisar');
    expect(nombres(/Leche Gloria 400 g/)).toHaveLength(2);
    expect(textos().filter((t) => t.includes('y 0 más'))).toEqual([]);
  });

  it('tocar una fila abre esa venta, y «Volver» regresa a la lista', async () => {
    lasTresDeHoy();
    const app = await abrir();
    await pulsar(/Papa amarilla/);
    expect(app.getPathname()).toBe(`/ventas/${idDeVenta(2)}`);
    await pulsar('Volver');
    expect(app.getPathname()).toBe('/ventas');
    expect(servidor.anulaciones()).toEqual([]);
  });

  it('dos toques seguidos en una fila abren una sola', async () => {
    lasTresDeHoy();
    const app = await abrir();
    const laFila = await boton(/Papa amarilla/);
    const { fireEvent } = jest.requireActual<typeof import('expo-router/testing-library')>(
      'expo-router/testing-library',
    );
    await fireEvent.press(laFila);
    await fireEvent.press(laFila);
    await avanzar(500);
    expect(app.getPathname()).toBe(`/ventas/${idDeVenta(2)}`);
    await pulsar('Volver');
    expect(app.getPathname()).toBe('/ventas');
  });
});

describe('CA-20 · las anuladas', () => {
  it('siguen en su lugar, en gris, tachadas, con «Anulada», y no suman', async () => {
    lasTresDeHoy();
    servidor.otroCelularAnula(idDeVenta(2));
    await abrir();
    await seLee('Vendiste');
    dice('Vendiste S/ 18.50 2 ventas', '1 anulada de S/ 2.30, no suma');
    diceEnOrden('Leche Gloria 400 g y 3 más', 'Papa amarilla', 'Anulada', 'Otro monto');
    expect(tachados('S/ 2.30')).toContain(true);
    expect(tachados('S/ 17.00')).toEqual([false]);
    expect(tachados('S/ 1.50')).toEqual([false]);
    expect(textos().filter((t) => t === 'Anulada')).toHaveLength(1);
    // Con lector.
    await boton('Venta anulada, S/ 2.30, 10:40 a. m.');
  });

  it('con varias dice cuántas y cuánto; con solo anuladas el día no está vacío', async () => {
    [1000, 1500, 1500].forEach((monto, i) => {
      yaVendida(servidor, i + 1, monto, [['otro', monto]], { hora: HOY - (i + 1) * MINUTO });
      servidor.otroCelularAnula(idDeVenta(i + 1));
    });
    await abrir();
    await seLee('Vendiste');
    dice('Vendiste S/ 0.00 0 ventas', '3 anuladas, S/ 40.00, no suman');
    noDice(T.hoyVacio, T.diaVacio);
    expect(botones(/^Venta anulada,/)).toHaveLength(3);
  });

  it('con una sola venta dice «1 venta»', async () => {
    yaVendida(servidor, 1, 450, [[LECHE, 1]]);
    await abrir();
    await seLee('Vendiste');
    dice('Vendiste S/ 4.50 1 venta');
    noDice('1 ventas');
  });
});

describe('CA-22 · de un día a otro', () => {
  it('dos botones; dice «Hoy», «Ayer» o la fecha, y se apagan donde no hay más', async () => {
    enVariosDias();
    await abrir();
    await seLee('Vendiste');
    expect(apagado(ANTERIOR)).toBe(false);
    expect(apagado(SIGUIENTE)).toBe(true);
    const va = async (nombre: string, dia: string, vendido: string) => {
      await pulsar(nombre);
      await seLee(vendido);
      expect(textos()).toContain(dia);
      dice(`Vendiste ${vendido}`);
    };
    await va(ANTERIOR, 'Ayer', 'S/ 6.00');
    expect(apagado(SIGUIENTE)).toBe(false);
    await va(ANTERIOR, '20 de diciembre', 'S/ 7.00');
    await va(ANTERIOR, '20 de diciembre de 2025', 'S/ 8.00');
    expect(apagado(ANTERIOR)).toBe(true);
    await va(SIGUIENTE, '20 de diciembre', 'S/ 7.00');
    await va(SIGUIENTE, 'Ayer', 'S/ 6.00');
    await va(SIGUIENTE, 'Hoy', 'S/ 5.00');
    expect(apagado(SIGUIENTE)).toBe(true);
  });

  it('mientras llega no dice que no hay ventas ni muestra la suma de otro día', async () => {
    enVariosDias();
    await abrir();
    await seLee('Vendiste');
    const soltar = servidor.retener('listar_ventas');
    await pulsar(ANTERIOR);
    noDice(T.hoyVacio, T.diaVacio);
    if (junto().includes('Ayer')) noDice('S/ 5.00');
    soltar('normal');
    await avanzar(500);
    dice('Vendiste S/ 6.00');
  });

  it(`sin ventas hoy: «${T.hoyVacio}», y se puede ir atrás`, async () => {
    yaVendida(servidor, 1, 600, [['otro', 600]], { hora: HOY - DIA_MS });
    await abrir();
    await seLee(T.hoyVacio);
    expect(textos()).toContain('Hoy');
    noDice(T.diaVacio);
    expect(apagado(ANTERIOR)).toBe(false);
    await pulsar(ANTERIOR);
    await seLee('Vendiste');
    noDice(T.hoyVacio);
  });

  it(`otro día sin ventas: «${T.diaVacio}»`, async () => {
    enVariosDias();
    await abrir();
    await seLee('Vendiste');
    // Se anuló todo en otro lado y el servidor ya no trae nada de ese día.
    const { status, cuerpo } = servidor.listaDe('2026-12-21');
    const suma = { ventas: 0, vendido: 0, anuladas: 0, anulado: 0 };
    servidor.responder('listar_ventas', { status, cuerpo: { ...cuerpo, ventas: [], suma } });
    await pulsar(ANTERIOR);
    await seLee(T.diaVacio);
    noDice(T.hoyVacio);
  });
});

describe('CA-22 · traer más', () => {
  const pedidas = () => servidor.de('listar_ventas').length;
  /** Las filas dibujadas. */
  const filas = () => botones(/Otro monto/).length;

  it('al llegar al final trae la siguiente, gira mientras tanto y no las pinta todas', async () => {
    muchasVentas(servidor, 120);
    await abrir();
    await seLee('120 ventas');
    dice('Vendiste S/ 120.00');
    expect(pedidas()).toBe(1);
    expect(filas()).toBeGreaterThan(0);
    expect(filas()).toBeLessThan(50);
    expect(girando()).toBe(false);
    const soltar = servidor.retener('listar_ventas');
    await alFondo();
    expect(girando()).toBe(true);
    soltar('normal');
    await avanzar(500);
    expect(girando()).toBe(false);
    expect(pedidas()).toBe(2);
    await alFondo();
    await alFondo();
    expect(pedidas()).toBe(3);
    expect(servidor.paginasPedidas().map(([, despuesDe]) => despuesDe)).toEqual([
      null,
      idDeVenta(71),
      idDeVenta(21),
    ]);
    expect(filas()).toBeLessThan(100);
    dice('Vendiste S/ 120.00 120 ventas');
  });

  it(`si falla: «${T.noMas}», sin decir que no hay internet; al tocarlo, prueba`, async () => {
    muchasVentas(servidor, 60);
    await abrir();
    await seLee('60 ventas');
    noDice(T.noMas);
    servidor.responder('listar_ventas', 'sin_conexion');
    await alFondo();
    await seLee(T.noMas);
    noDice(T.puedeHaberMas, T.ventasSinInternet);
    dice('Vendiste S/ 60.00 60 ventas');
    await pulsar(T.noMas);
    await seLee('60 ventas');
    noDice(T.noMas);
    expect(servidor.paginasPedidas().slice(1).map(([, despuesDe]) => despuesDe)).toEqual([
      idDeVenta(11),
      idDeVenta(11),
    ]);
  });
});

describe('CA-18 · sin internet', () => {
  it('al entrar lo dice, sin selector ni suma; «Probar de nuevo» la trae', async () => {
    lasTresDeHoy();
    servidor.cortado = true;
    await abrir();
    await seLee(T.ventasSinInternet);
    noDice('Vendiste', T.hoyVacio, T.puedeHaberMas);
    expect(botones(ANTERIOR)).toEqual([]);
    await boton('Volver');
    servidor.cortado = false;
    await pulsar('Probar de nuevo');
    await seLee('Vendiste');
    noDice(T.ventasSinInternet);
  });

  it('con la lista ya en pantalla se queda y lo avisa arriba; al volver la señal se quita', async () => {
    lasTresDeHoy();
    await abrir();
    await seLee('Vendiste');
    noDice(T.puedeHaberMas);
    servidor.cortado = true;
    await volverDelFondo(60);
    await seLee(T.puedeHaberMas);
    diceEnOrden(T.puedeHaberMas, 'Vendiste', 'Leche Gloria 400 g y 3 más');
    noDice(T.ventasSinInternet);
    servidor.cortado = false;
    await volverDelFondo(60);
    await seLee('Vendiste');
    noDice(T.puedeHaberMas);
  });

  it('sin salir de la pantalla, al volver la señal la pide sola y trae lo que se vendió mientras', async () => {
    lasTresDeHoy();
    await abrir();
    await seLee('Vendiste');
    servidor.cortado = true;
    await avanzar(31_000);
    await seLee(T.puedeHaberMas);
    yaVendida(servidor, 4, 500, [['otro', 500]], { hora: HOY + MINUTO / 2 });
    const pedidas = servidor.de('listar_ventas').length;
    servidor.cortado = false;
    await avanzar(6000);
    noDice(T.puedeHaberMas);
    dice('Vendiste S/ 25.80 4 ventas');
    // Una vez: al volver, no cada 5 segundos.
    expect(servidor.de('listar_ventas').length - pedidas).toBe(1);
  });
});

describe('CA-23 · con ventas por enviar', () => {
  function cola(cuantas: number) {
    const ventas = Array.from({ length: cuantas }, (_, i) =>
      ventaGuardada(100 + i, 300, [[GASEOSA, 1]], { hora: HOY - MINUTO }),
    );
    escribirVentasDeLa006({ cola: ventas });
    for (const { id } of ventas) servidor.trabadas.add(id);
  }
  const NOTA = /Faltan? enviar/;

  it.each([
    [1, 'Falta enviar 1 venta. No está en esta suma.'],
    [3, 'Faltan enviar 3 ventas. No están en esta suma.'],
  ])('%i: lo dice, no las suma, y al tocarlo abre «Ventas por enviar»', async (n, texto) => {
    lasTresDeHoy();
    cola(n);
    const app = await abrir();
    await seLee('Vendiste');
    dice(texto, 'Vendiste S/ 20.80 3 ventas');
    await pulsar(NOTA);
    expect(app.getPathname()).toBe('/por-enviar');
  });

  it('también con el día vacío y en otro día', async () => {
    yaVendida(servidor, 1, 600, [['otro', 600]], { hora: HOY - DIA_MS });
    cola(1);
    await abrir();
    await seLee(T.hoyVacio);
    await boton(NOTA);
    await pulsar(ANTERIOR);
    await seLee('Vendiste');
    await boton(NOTA);
  });

  it('cuando entra, la nota se va y la suma la cuenta', async () => {
    lasTresDeHoy();
    cola(1);
    await abrir();
    await seLee('Falta');
    servidor.trabadas.clear();
    await avanzar(31_000);
    await seLee('4 ventas');
    dice('Vendiste S/ 23.80 4 ventas');
    expect(botones(NOTA)).toEqual([]);
  });

  it('una no aceptada no cuenta como por enviar', async () => {
    lasTresDeHoy();
    escribirVentasDeLa006({
      cola: [ventaGuardada(100, 300, [[GASEOSA, 1]], { rechazo: 'Ese producto ya no está.' })],
    });
    await abrir();
    await seLee('Vendiste');
    expect(botones(NOTA)).toEqual([]);
  });
});

it('CA-9 · no dice quién vendió, ni costos, ni ganancia', async () => {
  lasTresDeHoy();
  await abrir();
  await seLee('Vendiste');
  const todo = [leido(), ...nombresTocables()].join(' ');
  expect(todo).not.toMatch(new RegExp(['gan', 'cost', 'vendedor', 'dueño'].map(escapar).join('|'), 'i'));
  expect(fila('Vendiste', 'S/ 20.80')).toEqual(['Vendiste', 'S/ 20.80']);
});
