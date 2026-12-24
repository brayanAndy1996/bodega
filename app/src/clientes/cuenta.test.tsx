// 15b «Cuenta» (spec 010: CA-22, CA-24, CA-29 y CA-30; plan.md, «Pantallas»; contrato/valores.md,
// «Fiados y cuenta»; docs/diseno 15b).
import tokens from '../../../docs/diseno/tokens.json';
import { avanzar, error, MENSAJE, prepararCelular, tocable } from '../acceso/tests/apoyo';
import { arrancar, boton, botones, HOY, leido, pulsar, seLee } from '../ventas/tests/pantallas';
import { cerrarApp } from '../productos/tests/catalogo';
import { colorDe, nombreLeido } from '../productos/tests/stock';
import { alFondo, dice, diceEnOrden, girando, noDice, TEXTO_009 } from '../ventas/tests/anular';
import { MINUTO } from '../ventas/tests/hechas';
import { CO_01_COMPLETO, irA } from '../ventas/tests/ventas';
import { ANGEL, CARMEN, idDeCliente, JULIO } from './tests/clientes';
import {
  abrirEn,
  fiar,
  hay,
  medidasDeSiempre,
  sinInternetDesdeAyer,
  TEXTO_010 as T,
} from './tests/pantallas';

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

const RUTA = `/cuenta/${CARMEN.id}`;
const MOVIMIENTO = /^Se llevó fiado/;
const movimientos = () => botones(MOVIMIENTO).map(nombreLeido);
const abrir = () => abrirEn(servidor, RUTA);
/** Los tres del dibujo: 17.00 de hoy, 4.50 de ayer y 8.00 del 18. Sin ellos no debía nada. */
function losDelDibujo() {
  servidor.clientes = [{ ...CARMEN, deuda: 0, ultima_vez: null }, ANGEL];
  servidor.otroCelularFia(CARMEN.id, 800, Date.parse('2026-12-18T14:30:00Z'));
  servidor.otroCelularFia(CARMEN.id, 450, Date.parse('2026-12-21T23:15:00Z'));
  return servidor.otroCelularFia(CARMEN.id, 1700, HOY);
}
/** Otro celular le fió `cuantos` de S/ 1.00, uno por minuto. */
function yaFiados(cuantos: number) {
  servidor.clientes = [{ ...CARMEN, deuda: 0, ultima_vez: null }];
  for (let i = cuantos; i > 0; i -= 1) servidor.otroCelularFia(CARMEN.id, 100, HOY - i * MINUTO);
}

describe('CA-24 · lo que se ve', () => {
  it('quién es, cuánto te debe y sus movimientos, del más nuevo al más antiguo', async () => {
    losDelDibujo();
    await abrir();
    await seLee('Movimientos');
    diceEnOrden(
      'Cuenta',
      'Sra. Carmen',
      '987 654 321',
      'Te debe S/ 29.50',
      'Movimientos',
      'Se llevó fiado', 'Hoy, 10:42 a. m.', 'S/ 17.00',
      'Se llevó fiado', 'Ayer, 6:15 p. m.', 'S/ 4.50',
      'Se llevó fiado', '18 de diciembre, 9:30 a. m.', 'S/ 8.00',
    );
    expect(movimientos()).toHaveLength(3);
    expect(movimientos()[0]).toMatch(/hoy, 10:42\sa\.\sm\..*S\/ 17\.00/i);
    noDice('Por enviar', 'Sin internet', T.movimientosSinInternet, T.sinMovimientos);
  });

  // 012, CA-5: lo que la 010 dejaba fuera.
  it('ofrece recordar la deuda por WhatsApp, debajo de «Registrar pago»', async () => {
    losDelDibujo();
    await abrir();
    await seLee('Te debe');
    diceEnOrden('Te debe S/ 29.50', 'Registrar pago', 'Recordar por WhatsApp', 'Movimientos');
    expect(await boton('Recordar por WhatsApp')).toBeEnabled();
  });

  // 012, CA-7: sin celular no muestra ningún número, y dice cómo agregarlo.
  it('sin celular no muestra ninguno, y dice cómo agregarlo para recordarle', async () => {
    servidor.clientes = [JULIO];
    await abrirEn(servidor, `/cuenta/${JULIO.id}`);
    await seLee('Don Julio del 302');
    dice('Te debe S/ 8.50');
    dice('Para recordarle, agrega su celular con el lápiz de arriba.');
    expect(leido()).not.toMatch(/\d{3} \d{3} \d{3}/);
    noDice('null', 'undefined');
  });

  it('sin deuda ni movimientos', async () => {
    await abrirEn(servidor, `/cuenta/${ANGEL.id}`);
    await seLee('Ángel Quispe');
    dice('No te debe nada.', T.sinMovimientos);
    noDice('Te debe S/', 'S/ 0.00');
    expect(movimientos()).toEqual([]);
  });

  it('tocar un movimiento abre esa venta, y volver regresa a la cuenta', async () => {
    const id = losDelDibujo();
    const app = await abrir();
    await pulsar(/^Se llevó fiado.*S\/\s17\.00/);
    expect(app.getPathname()).toBe(`/ventas/${id}`);
    await seLee('Fiaste');
    await pulsar('Volver');
    expect(app.getPathname()).toBe(RUTA);
    dice('Te debe S/ 29.50');
  });

  it('el lápiz se llama «Corregir a Sra. Carmen» y abre el formulario', async () => {
    const app = await abrir();
    await pulsar('Corregir a Sra. Carmen');
    expect(app.getPathname()).toBe(`/cliente/${CARMEN.id}`);
  });
});

describe('CA-22 y CA-24 · lo que falta enviar', () => {
  it('va primero, dice «Por enviar» en verde, suma, y abre su venta', async () => {
    losDelDibujo();
    const app = await abrir();
    servidor.cortado = true;
    const id = await fiar(CARMEN, ['otro', 650]);
    // 29.50 + 6.50.
    dice('Te debe S/ 36.00');
    expect(movimientos()).toHaveLength(4);
    expect(movimientos()[0]).toMatch(/por enviar.*S\/ 6\.50/i);
    expect(colorDe('Por enviar')).toBe(tokens.color.verde);
    await pulsar(/^Se llevó fiado.*S\/\s6\.50/);
    expect(app.getPathname()).toBe(`/ventas/${id}`);
    await pulsar('Volver');
    expect(app.getPathname()).toBe(RUTA);
  });

  it('al enviarse con la cuenta abierta sale una vez y la deuda no cambia', async () => {
    await abrir();
    const soltar = servidor.retener('vender');
    await fiar(CARMEN, ...CO_01_COMPLETO);
    dice('Te debe S/ 29.50', 'Por enviar');
    expect(movimientos()).toHaveLength(1);
    soltar('normal');
    await avanzar(31_000);
    expect(movimientos()).toHaveLength(1);
    expect(movimientos()[0]).toMatch(/hoy, 10:4\d.*S\/ 17\.00/i);
    dice('Te debe S/ 29.50');
    noDice('Por enviar');
  });

  it('sin internet: la deuda, lo por enviar y que los movimientos necesitan internet', async () => {
    await sinInternetDesdeAyer(servidor, { ruta: RUTA });
    await fiar(CARMEN, ...CO_01_COMPLETO);
    diceEnOrden(
      'Sra. Carmen', 'Te debe S/ 29.50', 'Movimientos', 'Se llevó fiado', 'Por enviar', 'S/ 17.00',
      T.movimientosSinInternet,
    );
    dice(T.deAyer);
    noDice(T.sinMovimientos);
  });

  it('sin internet y sin nada por enviar no dice que nunca se le fió', async () => {
    await sinInternetDesdeAyer(servidor, { ruta: RUTA });
    dice('Te debe S/ 12.50', T.movimientosSinInternet);
    noDice(T.sinMovimientos);
  });
});

describe('CA-24 · trae más al bajar', () => {
  const despuesDe = () => servidor.paginasDeCuenta();

  it('de 50 en 50, gira mientras tanto y no los pinta todos', async () => {
    yaFiados(120);
    await abrir();
    dice('Te debe S/ 120.00');
    expect(despuesDe()).toEqual([null]);
    expect(movimientos().length).toBeGreaterThan(0);
    const soltar = servidor.retener('ver_cuenta');
    await alFondo();
    expect(girando()).toBe(true);
    soltar('normal');
    await avanzar(500);
    expect(girando()).toBe(false);
    await alFondo();
    await alFondo();
    // La cuenta es de 120: tres páginas y ninguna repetida.
    expect(despuesDe()).toHaveLength(3);
    expect(new Set(despuesDe()).size).toBe(3);
    expect(movimientos().length).toBeLessThan(100);
  });

  it('si falla lo dice; al tocarlo, prueba otra vez', async () => {
    yaFiados(60);
    await abrir();
    servidor.responder('ver_cuenta', 'sin_conexion');
    await alFondo();
    await seLee(TEXTO_009.noMas);
    noDice(T.movimientosSinInternet);
    await pulsar(TEXTO_009.noMas);
    await avanzar(300);
    noDice(TEXTO_009.noMas);
    expect(despuesDe()).toHaveLength(3);
    expect(despuesDe()[1]).toBe(despuesDe()[2]);
  });
});

describe('CA-29 · un enlace a una cuenta', () => {
  it.each([idDeCliente(99), 'MarcaAjena'])('de alguien que no es de la bodega (%s)', async (id) => {
    const app = await abrirEn(servidor, `/cuenta/${id}`);
    await seLee(T.noExiste);
    noDice('Te debe', 'Movimientos', 'MarcaAjena', 'debe nada');
    expect(hay(/^Corregir/)).toBe(0);
    await pulsar('Ver mis fiados');
    expect(app.getPathname()).toBe('/fiados');
  });

  it('con lo que sea en la consulta, se ve lo guardado y no se envía nada', async () => {
    await abrirEn(servidor, `${RUTA}?nombre=MarcaAjena&deuda=64646&celular=964646464&pago=64646&total=64646`);
    await seLee('Sra. Carmen');
    dice('Te debe S/ 12.50');
    noDice('MarcaAjena', '646');
    for (const que of ['vender', 'crear_cliente', 'corregir_cliente'] as const) {
      expect(servidor.de(que)).toEqual([]);
    }
  });

  it('sin sesión, a la bienvenida y sin pedir nada', async () => {
    const app = await arrancar(HOY, RUTA);
    await avanzar(1000);
    await tocable('Empezar');
    expect(app.getPathname()).toBe('/');
    expect(servidor.pedidos).toEqual([]);
  });
});

it('CA-24 · si el servidor no responde, la deuda sigue a la vista', async () => {
  const caido = error(503, 'no_disponible', MENSAJE.noDisponible);
  servidor.responder('ver_cuenta', ...Array.from({ length: 5 }, () => caido));
  await abrir();
  await boton('Corregir a Sra. Carmen');
  dice('Te debe S/ 12.50', T.movimientosSinInternet);
});
