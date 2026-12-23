// 26 «Venta» (spec 009: CA-17, CA-18, CA-22 y CA-25; plan.md, «Pantallas»; valores.md,
// «Mensajes»; docs/diseno 26). La pregunta y lo que pasa al anular: `anular-pantalla.test.tsx`.
import {
  avanzar,
  conEspacioComun,
  error,
  MENSAJE,
  prepararCelular,
} from '../acceso/tests/apoyo';
import { nombreLeido, textos } from '../productos/tests/stock';
import {
  abrirRuta,
  dice,
  diceEnOrden,
  hayBoton,
  noDice,
  tachados,
  TEXTO_009 as T,
} from './tests/anular';
import { escribirVentasDeLa006, idDeVenta, ventaDeLa008 } from './tests/archivos';
import { DIA_MS, MINUTO, yaVendida } from './tests/hechas';
import { apagado } from './tests/sin-senal';
import { boton, botones, fila, HOY, pulsar, seLee } from './tests/pantallas';
import {
  CO_01_COMPLETO,
  efectivo,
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

const abrir = (id: string, ahora = HOY) => abrirRuta(servidor, `/ventas/${id}`, ahora);
const esLaFila = (...valores: string[]) => expect(fila(...valores)).toEqual(valores);
const coOne = () =>
  yaVendida(servidor, 1, 1700, CO_01_COMPLETO, { pago: efectivo(2000), hora: HOY });
const papa = (pago = efectivo(500), hora = HOY - 2 * MINUTO) =>
  yaVendida(servidor, 2, pago.medio === 'efectivo' ? 230 : 237, [['a', PAPA_3, pesa(677)]], {
    hora,
    pago,
  });
const sinPregunta = () => {
  noDice(T.titulo);
  expect(botones('Sí, anular')).toEqual([]);
  expect(servidor.anulaciones()).toEqual([]);
  expect(servidor.de('anular_venta')).toEqual([]);
};

describe('26 · lo que se ve', () => {
  it('CO-01: cuándo, cuánto, sus líneas, el pago, el vuelto y «Anular venta»', async () => {
    await abrir(coOne());
    await seLee('Cobraste');
    expect(textos()).toContain('Venta');
    await boton('Volver');
    diceEnOrden(
      'hoy, 10:42 a. m.',
      'Cobraste S/ 17.00',
      '1 × Leche Gloria 400 g S/ 4.50',
      '3 × Gaseosa 500 ml S/ 9.00',
      '0.571 kg · Papa amarilla S/ 2.00',
      '5 × Pan francés S/ 1.50',
      'Pagó en efectivo S/ 20.00',
      'Vuelto S/ 3.00',
    );
    noDice('Redondeo', 'Suma', 'Anulada', 'Había que');
    await boton('Anular venta');
    expect(apagado('Anular venta')).toBe(false);
    sinPregunta();
  });

  it('CO-02 · con redondeo: la suma, lo que se restó y lo cobrado', async () => {
    await abrir(papa());
    await seLee('Cobraste');
    esLaFila('Cobraste', 'S/ 2.30');
    esLaFila('0.677 kg · Papa amarilla', 'S/ 2.37');
    esLaFila('Suma', 'S/ 2.37');
    esLaFila('Redondeo', '− S/ 0.07');
    esLaFila('Pagó en efectivo', 'S/ 5.00');
    esLaFila('Vuelto', 'S/ 2.70');
  });

  it.each([
    [YAPE, 'Pagó con Yape o Plin'],
    [TARJETA, 'Pagó con tarjeta'],
  ])('con $medio dice cómo pagó, sin redondeo ni vuelto', async (pago, texto) => {
    await abrir(papa(pago));
    await seLee('Cobraste');
    dice('Cobraste S/ 2.37', texto);
    noDice('Redondeo', 'Vuelto', 'efectivo');
  });

  it('«Otro monto», con su importe', async () => {
    await abrir(yaVendida(servidor, 1, 305, [['otro', 305]]));
    await seLee('Cobraste');
    esLaFila('Otro monto', 'S/ 3.05');
  });

  it('de ayer dice «ayer», y el nombre es el que tenía al venderse', async () => {
    const id = yaVendida(servidor, 1, 450, [[LECHE, 1]], { hora: HOY - DIA_MS });
    servidor.otroCelular({ id: LECHE.id, nombre: 'Leche con otro nombre', precio: 900 });
    await abrir(id);
    await seLee('Cobraste');
    dice('ayer, 10:42 a. m.', '1 × Leche Gloria 400 g S/ 4.50');
    noDice('otro nombre', 'S/ 9.00');
  });

  it('anulada de antes: cuándo, cuánto había que devolver, el total tachado y sin botón', async () => {
    const id = papa();
    irA(HOY + 23 * MINUTO);
    servidor.otroCelularAnula(id);
    await abrir(id, HOY + 30 * MINUTO);
    await seLee('Cobraste');
    diceEnOrden(
      'Anulada hoy, 11:05 a. m.',
      'Había que devolver S/ 2.30 en efectivo.',
      'Cobraste',
      'S/ 2.30',
    );
    expect(tachados('S/ 2.30')).toContain(true);
    expect(botones('Anular venta')).toEqual([]);
    expect(botones('Listo')).toEqual([]);
    noDice('Venta anulada', T.titulo);
    expect(textos().map(conEspacioComun).join(' ')).not.toMatch(/Devuelve /);
  });

  it.each([
    [YAPE, 'Había que devolver S/ 2.37 con Yape o Plin.'],
    [TARJETA, 'Había que anular el cobro de S/ 2.37 en la máquina de tarjetas.'],
  ])('anulada con $medio', async (pago, frase) => {
    const id = papa(pago);
    servidor.otroCelularAnula(id);
    await abrir(id);
    await seLee('Cobraste');
    dice(frase);
  });
});

describe('CA-25 · un enlace solo muestra', () => {
  it.each([
    '',
    '?preguntar=1',
    '?pregunta=true&anular=si',
    '?anular=1&confirmar=1&accion=anular',
    '?abrirPregunta=true#anular',
  ])('con «%s»: ni pregunta ni anula', async (cola) => {
    const id = coOne();
    await abrirRuta(servidor, `/ventas/${id}${cola}`);
    await seLee('Cobraste');
    await avanzar(2000);
    await boton('Anular venta');
    sinPregunta();
  });

  it.each([idDeVenta(99), 'no-es-una-venta', 'anular'])(
    'a «%s»: «Esa venta no está en tus cuentas.» y «Volver»',
    async (id) => {
      coOne();
      await abrirRuta(servidor, `/ventas/${id}?preguntar=1`);
      await seLee(MENSAJE.ventaNoExiste);
      expect(botones('Volver').length).toBeGreaterThan(0);
      noDice('Cobraste', 'Leche');
      expect(botones('Anular venta')).toEqual([]);
      sinPregunta();
    },
  );
});

describe('CA-17 · la venta que no ha llegado', () => {
  const DE_AHORA = ventaDeLa008(1, 1700, CO_01_COMPLETO, {
    hora: HOY - 5_000,
    pago: efectivo(2000),
  });
  const LINEAS = [
    '1 × Leche Gloria 400 g S/ 4.50',
    '3 × Gaseosa 500 ml S/ 9.00',
    '0.571 kg · Papa amarilla S/ 2.00',
    '5 × Pan francés S/ 1.50',
  ];

  it.each([
    ['sin internet', () => (servidor.cortado = true)],
    ['si el servidor no la puede recibir', () => servidor.trabadas.add(DE_AHORA.id)],
  ])('%s: sus líneas, su total, el aviso y «Ver ventas por enviar»', async (_, preparar) => {
    preparar();
    escribirVentasDeLa006({ cola: [DE_AHORA] });
    const app = await abrir(DE_AHORA.id);
    await avanzar(4000);
    await seLee('Cobraste');
    diceEnOrden('hoy, 10:41 a. m.', 'Cobraste S/ 17.00', ...LINEAS, T.enCola);
    expect(botones('Anular venta')).toEqual([]);
    sinPregunta();
    await pulsar('Ver ventas por enviar');
    expect(app.getPathname()).toBe('/por-enviar');
  });

  it('una no aceptada no ofrece anular y dice por qué', async () => {
    escribirVentasDeLa006({
      cola: [{ ...DE_AHORA, rechazo: MENSAJE.productoNoExiste }],
    });
    const app = await abrir(DE_AHORA.id);
    await seLee('Cobraste');
    diceEnOrden('Cobraste S/ 17.00', ...LINEAS, T.noAceptada);
    noDice(T.enCola);
    expect(botones('Anular venta')).toEqual([]);
    expect(servidor.de('ver_venta')).toEqual([]);
    sinPregunta();
    await pulsar('Ver ventas por enviar');
    expect(app.getPathname()).toBe('/por-enviar');
  });
});

describe('CA-25 · un enlace con el identificador en mayúsculas', () => {
  it('a una venta que falta enviar: la muestra sin pedirla una y otra vez, y al llegar se anula', async () => {
    const enCola = ventaDeLa008(1, 1700, CO_01_COMPLETO, {
      hora: HOY - 5_000,
      pago: efectivo(2000),
    });
    expect(enCola.id.toUpperCase()).not.toBe(enCola.id);
    servidor.cortado = true;
    escribirVentasDeLa006({ cola: [enCola] });
    await abrir(enCola.id.toUpperCase());
    await avanzar(4000);
    dice('Cobraste S/ 17.00', T.enCola);
    // Quieta: solo quedan los intentos de cada 30 segundos.
    const antes = servidor.de('vender').length;
    await avanzar(20_000);
    expect(servidor.de('vender').length - antes).toBeLessThanOrEqual(1);
    servidor.cortado = false;
    await avanzar(31_000);
    noDice(T.enCola);
    await pulsar('Anular venta');
    await avanzar(700);
    await pulsar('Sí, anular');
    await seLee('Venta anulada');
    expect(servidor.anulaciones()).toMatchObject([{ venta: enCola.id }]);
  });
});

describe('CA-18 · sin internet', () => {
  it('con la venta a la vista: lo dice, «Anular venta» apagado, y al volver se enciende solo', async () => {
    await abrir(coOne());
    await seLee('Cobraste');
    noDice(T.anularSinInternet);
    servidor.cortado = true;
    await avanzar(31_000);
    await seLee(T.anularSinInternet);
    expect(apagado('Anular venta')).toBe(true);
    await pulsar('Anular venta');
    sinPregunta();
    dice('Cobraste S/ 17.00', '1 × Leche Gloria 400 g');
    servidor.cortado = false;
    await avanzar(31_000);
    noDice(T.anularSinInternet);
    expect(apagado('Anular venta')).toBe(false);
  });

  it('al abrirla sin internet no hay nada que anular y lo dice; después se ve', async () => {
    const id = coOne();
    servidor.cortado = true;
    await abrir(id);
    await avanzar(4000);
    await seLee('internet');
    expect(textos().join(' ')).toMatch(/necesitas internet/i);
    noDice('Cobraste');
    if (hayBoton('Anular venta')) expect(apagado('Anular venta')).toBe(true);
    await boton('Volver');
    sinPregunta();
    servidor.cortado = false;
    await avanzar(31_000);
    if (hayBoton('Probar de nuevo')) await pulsar('Probar de nuevo');
    await seLee('Cobraste');
    expect(apagado('Anular venta')).toBe(false);
  });

  it('con «Probar de nuevo» se pide otra vez sin esperar, y se abre si ya contesta', async () => {
    const id = coOne();
    for (let i = 0; i < 2; i += 1) {
      servidor.responder('ver_venta', error(503, 'no_disponible', MENSAJE.noDisponible));
    }
    await abrir(id);
    await seLee('Necesitas internet para ver esta venta.');
    await pulsar('Probar de nuevo');
    await seLee('Necesitas internet para ver esta venta.');
    noDice('Cobraste');
    await pulsar('Probar de nuevo');
    await seLee('Cobraste');
    expect(servidor.de('ver_venta')).toHaveLength(3);
    expect(apagado('Anular venta')).toBe(false);
  });
});

it('CA-9 · no dice quién vendió, ni costos, ni marcas', async () => {
  const id = yaVendida(servidor, 1, 999, [[LECHE, 1]]);
  await abrir(id);
  await seLee('Cobraste');
  noDice('9.99', 'ganancia', 'costo', 'vendedor', 'marcada');
  expect(botones(/Anular venta/).map(nombreLeido)).toEqual(['Anular venta']);
});
