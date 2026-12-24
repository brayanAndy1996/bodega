// WhatsApp en «Venta lista», «Venta» y «Cuenta» (spec 012, CA-1 a CA-11; contrato/valores.md). La
// app entera, con `Linking.openURL` simulado. Nombres, celulares y montos inventados. Las medidas
// (CA-12), en `medidas.test.tsx`.
import { router } from 'expo-router';
import { act, screen } from 'expo-router/testing-library';
import { Alert, Linking } from 'react-native';

import { avanzar, BODEGA, error, MENSAJE, prepararCelular } from '../acceso/tests/apoyo';
import { ANGEL, CARMEN, CLIENTES, JULIO } from '../clientes/tests/clientes';
import { fiadoTrabado, losPagos, unPago } from '../clientes/tests/pagos';
import {
  abrirEn,
  fiandoCo01,
  fiar,
  persona,
  sinInternetDesdeAyer,
  vuelveLaSenal,
} from '../clientes/tests/pantallas';
import { cerrarApp } from '../productos/tests/catalogo';
import { teclaAtras } from '../productos/tests/stock';
import { dice, noDice, toqueSeco } from '../ventas/tests/anular';
import { MINUTO, yaVendida } from '../ventas/tests/hechas';
import { apagado } from '../ventas/tests/sin-senal';
import {
  abrirInicio,
  arrancar,
  billete,
  boton,
  botones,
  CON_TARJETA,
  cerrar,
  confirmar,
  elegir,
  HOY,
  irACobrar,
  leido,
  pulsar,
  seLee,
  venderDeTodo,
  YAPE_PLIN,
} from '../ventas/tests/pantallas';
import {
  CO_01_COMPLETO,
  efectivo,
  fiadoA,
  GASEOSA,
  irA,
  LECHE,
  PAN,
  PAPA_3,
  type Pedida,
  pesa,
  por,
  TARJETA,
  TIENDA_POR_KILO,
  YAPE,
} from '../ventas/tests/ventas';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

const ENVIAR = 'Enviar detalle por WhatsApp';
const RECORDAR = 'Recordar por WhatsApp';
const SIN_INTERNET = 'WhatsApp y anular necesitan internet';
const NO_SE_ABRIO = 'No se pudo abrir WhatsApp.';
const QUE_REVISAR = 'Revisa que esté instalado en este celular.';
const SIN_CELULAR = 'Para recordarle, agrega su celular con el lápiz de arriba.';
const EN_DUDA = 'Primero termina el pago que no sabemos si se anotó.';
const PREGUNTA = '¿Recordarle ahora?';
const AHORA = 'Recordarle ahora';
const DESPUES = 'Mejor después';

const METODOS = ['log', 'info', 'warn', 'error', 'debug', 'trace'] as const;
let servidor: ReturnType<typeof prepararCelular>;
let abrir: jest.SpyInstance;
let escrito: jest.SpyInstance[];
const nombreDeAntes = BODEGA.nombre;
beforeEach(() => {
  BODEGA.nombre = 'Bodega Rosita';
  jest.useFakeTimers();
  irA(HOY);
  servidor = prepararCelular();
  abrir = jest.spyOn(Linking, 'openURL');
  abrir.mockReset().mockResolvedValue(true);
  escrito = [...METODOS.map((m) => jest.spyOn(console, m)), jest.spyOn(Alert, 'alert')];
});
afterEach(async () => {
  await cerrarApp();
  BODEGA.nombre = nombreDeAntes;
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

// ---------------------------------------------------------------- apoyo

const abiertos = () => abrir.mock.calls.map(([url]) => url as string);
/** El enlace que corresponde a ese texto escrito a mano. */
const enlace = (celular: string, texto: string) =>
  `https://wa.me/${celular}?text=${encodeURIComponent(texto)}`;

const CUANDO = '22 de diciembre de 2026, 10:42\u00a0a.\u00a0m.';
const detalle = (lineas: string[], cierre: string[]) =>
  ['Bodega Rosita', CUANDO, '', ...lineas, '', ...cierre, '', '¡Gracias por su compra!', 'No es boleta ni factura.'].join('\n');
const LINEAS_CO_01 = [
  '1 x Leche Gloria 400 g: S/\u00a04.50',
  '3 x Gaseosa 500 ml: S/\u00a09.00',
  '5 x Pan francés: S/\u00a01.50',
  '0.571 kg de Papa amarilla: S/\u00a02.00',
];
const co01 = (renglon: string) => detalle(LINEAS_CO_01, ['*Total: S/\u00a017.00*', renglon]);
/** En el orden del mensaje de valores.md. */
const CO_01: Pedida[] = [[LECHE, 1], [GASEOSA, 3], [PAN, 5], ['papa', PAPA_3, por(200)]];
const PAPA_677: Pedida[] = [['pesada', PAPA_3, pesa(677)]];

type Caso = {
  que: string;
  pedidas: Pedida[];
  medio?: RegExp;
  pago: Parameters<typeof yaVendida>[4] extends { pago?: infer P } | undefined ? P : never;
  total: number;
  texto: string;
};
const CASOS: Caso[] = [
  {
    que: 'CO-01 pagada con S/ 20.00',
    pedidas: CO_01,
    medio: billete('S/ 20'),
    pago: efectivo(2000),
    total: 1700,
    texto: co01('Pagó en efectivo S/\u00a020.00. Vuelto: S/\u00a03.00'),
  },
  {
    que: '677 g de papa, con redondeo, pagados con S/ 5.00',
    pedidas: PAPA_677,
    medio: billete('S/ 5'),
    pago: efectivo(500),
    total: 230,
    texto: detalle(
      ['0.677 kg de Papa amarilla: S/\u00a02.37'],
      [
        'Suma: S/\u00a02.37',
        'Redondeo: −\u00a0S/\u00a00.07',
        '*Total: S/\u00a02.30*',
        'Pagó en efectivo S/\u00a05.00. Vuelto: S/\u00a02.70',
      ],
    ),
  },
  {
    que: '«Otro monto», justo',
    pedidas: [['otro', 150]],
    pago: efectivo(150),
    total: 150,
    texto: detalle(['Otro monto: S/\u00a01.50'], ['*Total: S/\u00a01.50*', 'Pagó en efectivo.']),
  },
  { que: 'con Yape o Plin', pedidas: CO_01, medio: YAPE_PLIN, pago: YAPE, total: 1700, texto: co01('Pagó con Yape o Plin.') },
  { que: 'con tarjeta', pedidas: CO_01, medio: CON_TARJETA, pago: TARJETA, total: 1700, texto: co01('Pagó con tarjeta.') },
];

/** Cobra eso desde «Inicio» y queda en «Venta lista». */
async function cobrar({ pedidas, medio }: Pick<Caso, 'pedidas' | 'medio'>) {
  const app = await abrirInicio(servidor, TIENDA_POR_KILO);
  // La hora de la venta es la de `HOY`, a las 10:42.
  irA(HOY);
  await venderDeTodo(...pedidas);
  await irACobrar();
  if (medio) await elegir(medio);
  await confirmar();
  return app;
}
/** CO-01 fiada a esa persona, hasta «Venta lista». */
async function fiarCo01(cliente: { nombre: string }) {
  const app = await fiandoCo01(servidor);
  await elegir(persona(cliente.nombre));
  await pulsar(`Fiar S/ 17.00 a ${cliente.nombre}`);
  await seLee('Venta registrada');
  return app;
}
/** Una venta que ya está en el servidor, abierta en «Venta». */
async function abrirVenta(
  { pedidas, pago, total }: Pick<Caso, 'pedidas' | 'pago' | 'total'>,
  clientes = CLIENTES,
) {
  servidor.productos = TIENDA_POR_KILO;
  servidor.clientes = clientes;
  const id = yaVendida(servidor, 1, total, pedidas, { pago, hora: HOY });
  const app = await abrirEn(servidor, `/ventas/${id}`, clientes);
  await seLee('Anular venta');
  return app;
}
const irAVentaHecha = async () => {
  const [hecha] = servidor.ventas();
  await act(() => router.navigate(`/ventas/${hecha!.id}`));
  await avanzar(1000);
  await seLee('Anular venta');
};

// ---------------------------------------------------------------- CA-1, CA-2 y CA-3

describe('CA-1 y CA-2 · el detalle, desde «Venta lista» y desde «Venta»', () => {
  it.each(CASOS)('$que', async (caso) => {
    await cobrar(caso);
    await pulsar(ENVIAR);
    expect(abiertos()).toEqual([enlace('', caso.texto)]);
    await irAVentaHecha();
    await avanzar(1500);
    await pulsar(ENVIAR);
    expect(abiertos()).toEqual([enlace('', caso.texto), enlace('', caso.texto)]);
    // El detalle nunca pregunta por el horario ni dice «enviado».
    noDice(PREGUNTA);
    expect(leido()).not.toMatch(/enviado/i);
  });

  it.each([
    ['«Venta lista»', () => fiarCo01(CARMEN)],
    ['«Venta»', () => abrirVenta({ pedidas: CO_01, pago: fiadoA(CARMEN), total: 1700 })],
  ])('CA-3 · fiada a quien tiene celular, desde %s: abre su chat y no la nombra', async (_, ir) => {
    await ir();
    await pulsar(ENVIAR);
    const [url, ...otras] = abiertos();
    expect(otras).toEqual([]);
    expect(url!.startsWith('https://wa.me/51987654321?text=')).toBe(true);
    const texto = decodeURIComponent(url!.split('?text=')[1]!);
    expect(texto).toContain('*Total: S/\u00a017.00*\nFiado. Anotado en su cuenta.\n');
    expect(texto).not.toMatch(/Carmen|29\.50|12\.50|debe|por pagar|costo/i);
  });

  it.each([
    ['«Venta lista»', () => fiarCo01(JULIO)],
    ['«Venta»', () => abrirVenta({ pedidas: CO_01, pago: fiadoA(JULIO), total: 1700 })],
  ])('CA-3 · fiada a quien no tiene celular, desde %s: WhatsApp pregunta a quién', async (_, ir) => {
    await ir();
    await pulsar(ENVIAR);
    expect(abiertos()).toHaveLength(1);
    expect(abiertos()[0]!.startsWith('https://wa.me/?text=')).toBe(true);
    expect(decodeURIComponent(abiertos()[0]!)).not.toMatch(/Julio|25\.50|8\.50/);
  });

  it('el detalle de una venta nunca pregunta, ni de noche en domingo', async () => {
    await abrirVenta(CASOS[0]!);
    irA(Date.parse('2026-12-27T22:00:00-05:00'));
    await pulsar(ENVIAR);
    noDice(PREGUNTA);
    expect(abiertos()).toHaveLength(1);
  });
});

// ---------------------------------------------------------------- CA-4

describe('CA-4 · cuándo no se ofrece', () => {
  it('una anulada desde aquí deja de ofrecerlo', async () => {
    await abrirVenta(CASOS[0]!);
    expect(botones(ENVIAR)).toHaveLength(1);
    await pulsar('Anular venta');
    await avanzar(700);
    // Con la pregunta puesta no se ve.
    expect(botones(ENVIAR)).toHaveLength(0);
    await pulsar('Sí, anular');
    await seLee('Venta anulada');
    expect(botones(ENVIAR)).toHaveLength(0);
  });

  it('una que ya estaba anulada', async () => {
    servidor.productos = TIENDA_POR_KILO;
    const id = yaVendida(servidor, 1, 1700, CO_01, { pago: YAPE, hora: HOY - MINUTO });
    servidor.otroCelularAnula(id);
    await abrirEn(servidor, `/ventas/${id}`);
    await seLee('Anulada');
    expect(botones(ENVIAR)).toHaveLength(0);
  });

  it('una no aceptada, ni en «Venta lista» ni en «Venta»', async () => {
    const app = await fiandoCo01(servidor);
    await elegir(persona('Sra. Carmen'));
    servidor.responder('vender', error(404, 'cliente_no_existe', MENSAJE.clienteNoExiste));
    await pulsar('Fiar S/ 17.00 a Sra. Carmen');
    await seLee('El servidor no aceptó esta venta.');
    expect(app.getPathname()).toBe('/venta-lista');
    expect(botones(ENVIAR)).toHaveLength(0);
    await cerrar();
    await abrirEn(servidor, '/inicio', CLIENTES);
    servidor.responder('vender', error(404, 'cliente_no_existe', MENSAJE.clienteNoExiste));
    const id = await fiar(CARMEN, ...CO_01_COMPLETO);
    await cerrar();
    await arrancar(HOY, `/ventas/${id}`);
    await avanzar(1000);
    await seLee('Este fiado no entró');
    expect(botones(ENVIAR)).toHaveLength(0);
  });

  it('en «Venta», una por enviar; en «Venta lista» sí, con internet', async () => {
    await abrirEn(servidor, '/inicio', CLIENTES);
    const id = await fiadoTrabado(servidor, () => fiar(CARMEN, ...CO_01_COMPLETO));
    await cerrar();
    await arrancar(HOY, `/ventas/${id}`);
    await avanzar(4000);
    await seLee('todavía no llegó');
    expect(botones(ENVIAR)).toHaveLength(0);
  });
});

// ---------------------------------------------------------------- CA-5, CA-6 y CA-7

/** El martes 22 a las 10:00 en Lima. */
const MARTES_10 = Date.parse('2026-12-22T10:00:00-05:00');
const CON_DEUDA = { ...CARMEN, deuda: 2950 };
const RECORDATORIO = (soles: string) =>
  `Hola. Le saluda Bodega Rosita.\nLe recordamos que tiene S/\u00a0${soles} por pagar.\nSi ya pagó, no tome en cuenta este mensaje. ¡Gracias!`;

async function cuentaDe(cliente: typeof CARMEN) {
  const app = await abrirEn(servidor, `/cuenta/${cliente.id}`, [cliente, JULIO, ANGEL]);
  irA(MARTES_10);
  await seLee('Movimientos');
  return app;
}

describe('CA-5 · recordar una deuda', () => {
  it('a la Sra. Carmen, un martes a las 10: el enlace exacto, sin su nombre y sin preguntar', async () => {
    await cuentaDe(CON_DEUDA);
    await pulsar(RECORDAR);
    expect(abiertos()).toEqual([
      'https://wa.me/51987654321?text=Hola.%20Le%20saluda%20Bodega%20Rosita.%0ALe%20recordamos%20que%20tiene%20S%2F%C2%A029.50%20por%20pagar.%0ASi%20ya%20pag%C3%B3%2C%20no%20tome%20en%20cuenta%20este%20mensaje.%20%C2%A1Gracias!',
    ]);
    noDice(PREGUNTA);
    expect(leido()).not.toMatch(/enviado/i);
  });

  it('dice lo que debe al tocar: otro celular cobró una parte', async () => {
    await cuentaDe(CON_DEUDA);
    servidor.otroCelularPaga(CARMEN.id, 1000);
    await avanzar(31_000);
    await seLee('S/ 19.50');
    irA(MARTES_10);
    await pulsar(RECORDAR);
    expect(abiertos()).toEqual([enlace('51987654321', RECORDATORIO('19.50'))]);
  });

  it('la bodega con «&», «#», «%», tildes y emoji llega entera en el enlace', async () => {
    BODEGA.nombre = 'Doña Peña & Hijos #2 100% 🛒';
    await cuentaDe(CON_DEUDA);
    await pulsar(RECORDAR);
    const url = new URL(abiertos()[0]!);
    expect(url.pathname).toBe('/51987654321');
    expect(url.hash).toBe('');
    expect([...url.searchParams.keys()]).toEqual(['text']);
    expect(url.searchParams.get('text')).toBe(
      RECORDATORIO('29.50').replace('Bodega Rosita', 'Doña Peña & Hijos #2 100% 🛒'),
    );
  });
});

describe('CA-6 · con un fiado por enviar', () => {
  it('el mensaje dice lo del servidor, S/ 12.50, y la pantalla lo avisa', async () => {
    await abrirEn(servidor, '/inicio', CLIENTES);
    await fiadoTrabado(servidor, () => fiar(CARMEN, ...CO_01_COMPLETO));
    await act(() => router.navigate(`/cuenta/${CARMEN.id}`));
    await avanzar(1000);
    irA(MARTES_10);
    await seLee('El mensaje dirá S/ 12.50: falta enviar S/ 17.00 que se llevó.');
    dice('S/ 29.50');
    expect(apagado(RECORDAR)).toBe(false);
    await pulsar(RECORDAR);
    expect(abiertos()).toEqual([enlace('51987654321', RECORDATORIO('12.50'))]);
  });
});

describe('CA-7 · cuándo no se puede recordar', () => {
  it.each([
    ['no debe', { ...CARMEN, deuda: 0 }],
    ['tiene a favor', { ...CARMEN, deuda: -500 }],
  ])('si en el servidor %s, el botón no sale', async (_, cliente) => {
    await cuentaDe(cliente);
    expect(botones(RECORDAR)).toHaveLength(0);
  });

  it('si solo debe lo que está por enviar, tampoco', async () => {
    await abrirEn(servidor, '/inicio', [{ ...CARMEN, deuda: 0 }]);
    await fiadoTrabado(servidor, () => fiar(CARMEN, ...CO_01_COMPLETO));
    await act(() => router.navigate(`/cuenta/${CARMEN.id}`));
    await avanzar(1000);
    await seLee('Te debe S/ 17.00');
    expect(botones(RECORDAR)).toHaveLength(0);
  });

  it('sin celular está apagado, dice cómo agregarlo y no abre nada', async () => {
    await cuentaDe(JULIO);
    expect(apagado(RECORDAR)).toBe(true);
    dice(SIN_CELULAR);
    await toqueSeco(await boton(RECORDAR));
    await avanzar(300);
    expect(abiertos()).toEqual([]);
    noDice(PREGUNTA);
  });

  it('con un pago suyo sin confirmar, apagado y lo dice', async () => {
    await abrirEn(servidor, '/inicio', [CON_DEUDA]);
    servidor.responder('registrar_pago', 'sin_conexion');
    await act(async () => void (await losPagos().anotarPago(unPago(1, CARMEN, 1000))));
    await act(() => router.navigate(`/cuenta/${CARMEN.id}`));
    await avanzar(1000);
    irA(MARTES_10);
    await seLee(EN_DUDA);
    expect(apagado(RECORDAR)).toBe(true);
    await toqueSeco(await boton(RECORDAR));
    await avanzar(300);
    expect(abiertos()).toEqual([]);
  });
});

// ---------------------------------------------------------------- CA-8 y CA-11 (la pregunta)

const RESTRINGIDAS = [
  ['2026-12-25T10:00', 'Hoy es feriado.'],
  ['2026-12-26T10:00', 'Hoy es sábado.'],
  ['2026-12-27T10:00', 'Hoy es domingo.'],
  ['2026-12-22T20:00', 'Ya pasaron las 8 de la noche.'],
  ['2026-12-23T06:59', 'Todavía no son las 7 de la mañana.'],
] as const;
const ponerHora = (cuando: string) => irA(Date.parse(`${cuando}:00-05:00`));
const RECORDATORIO_29 = enlace('51987654321', RECORDATORIO('29.50'));

async function preguntando(cuando: string = '2026-12-27T10:00') {
  const app = await cuentaDe(CON_DEUDA);
  ponerHora(cuando);
  await fireRecordar();
  await seLee(PREGUNTA);
  return app;
}
/** Toca sin dejar pasar tiempo: la pregunta aparece en el acto. */
const fireRecordar = async () => toqueSeco(await boton(RECORDAR));

describe('CA-8 · en horario restringido, primero la pregunta', () => {
  it.each(RESTRINGIDAS)('%s: «%s», sin abrir nada', async (cuando, motivo) => {
    await preguntando(cuando);
    dice(
      PREGUNTA,
      motivo,
      'Es un horario restringido para cobrar.',
      'Mejor recuérdale de lunes a viernes, de 7 de la mañana a 8 de la noche, si no es feriado.',
    );
    await boton(AHORA);
    await boton(DESPUES);
    expect(abiertos()).toEqual([]);
  });

  it('a las 19:59 abre sin preguntar, y un minuto después ya pregunta: la hora se lee al tocar', async () => {
    await cuentaDe(CON_DEUDA);
    ponerHora('2026-12-22T19:59');
    await pulsar(RECORDAR);
    expect(abiertos()).toEqual([RECORDATORIO_29]);
    noDice(PREGUNTA);
    ponerHora('2026-12-22T20:00');
    await avanzar(1100);
    await pulsar(RECORDAR);
    await seLee(PREGUNTA);
    expect(abiertos()).toHaveLength(1);
  });

  it('«Recordarle ahora» abre WhatsApp y cierra la pregunta', async () => {
    await preguntando();
    await avanzar(700);
    await pulsar(AHORA);
    expect(abiertos()).toEqual([RECORDATORIO_29]);
    noDice(PREGUNTA);
  });

  it('«Mejor después» la cierra sin abrir nada', async () => {
    await preguntando();
    await avanzar(700);
    await pulsar(DESPUES);
    noDice(PREGUNTA);
    expect(abiertos()).toEqual([]);
    expect(botones(RECORDAR)).toHaveLength(1);
  });

  it('atrás la cierra sin abrir nada, y se sigue en «Cuenta»', async () => {
    const atras = teclaAtras();
    const app = await preguntando();
    await avanzar(700);
    await atras();
    noDice(PREGUNTA);
    expect(abiertos()).toEqual([]);
    expect(app.getPathname()).toBe(`/cuenta/${CARMEN.id}`);
  });
});

describe('CA-11 · dos toques y la espera', () => {
  it('«Recordarle ahora» no responde en los primeros 600 ms', async () => {
    await preguntando();
    await toqueSeco(await boton(AHORA));
    await avanzar(500);
    await toqueSeco(await boton(AHORA));
    expect(abiertos()).toEqual([]);
    dice(PREGUNTA);
    await avanzar(150);
    await toqueSeco(await boton(AHORA));
    await avanzar(300);
    expect(abiertos()).toEqual([RECORDATORIO_29]);
  });

  it.each([
    ['«Cuenta»', RECORDAR, () => cuentaDe(CON_DEUDA)],
    ['«Venta»', ENVIAR, () => abrirVenta(CASOS[0]!)],
    ['«Venta lista»', ENVIAR, () => cobrar(CASOS[0]!)],
  ])('en %s, dos toques seguidos abren una vez, y al volver responde otra vez', async (_, nombre, ir) => {
    await ir();
    const elBoton = await boton(nombre);
    await toqueSeco(elBoton);
    await toqueSeco(elBoton);
    await avanzar(300);
    await toqueSeco(await boton(nombre));
    expect(abiertos()).toHaveLength(1);
    await avanzar(1000);
    await pulsar(nombre);
    expect(abiertos()).toHaveLength(2);
    expect(abiertos()[1]).toBe(abiertos()[0]);
  });
});

// ---------------------------------------------------------------- CA-9

const LUGARES = [
  ['«Venta lista»', ENVIAR, () => fiarCo01(CARMEN)],
  ['«Venta»', ENVIAR, () => abrirVenta({ pedidas: CO_01, pago: fiadoA(CARMEN), total: 1700 })],
  ['«Cuenta»', RECORDAR, () => cuentaDe(CON_DEUDA)],
] as const;

/** Todo lo que se escribió en la consola o en una ventana de aviso, errores incluidos. */
const loEscrito = () =>
  escrito
    .flatMap((espia) => espia.mock.calls as unknown[][])
    .map((llamada) =>
      llamada
        .map((a) => (a instanceof Error ? `${a.message} ${a.stack}` : JSON.stringify(a)))
        .join(' '),
    );
const DE_ELLA = /wa\.me|987654321|987 654 321|Carmen|Fiado\.|Le saluda|Le%20saluda|por%20pagar|por pagar|boleta/;

describe('CA-9 · si WhatsApp no se abre', () => {
  it.each(LUGARES)('%s lo dice, nada más cambia y nada de eso se escribe', async (_, nombre, ir) => {
    const app = await ir();
    await avanzar(1000);
    const donde = app.getPathname();
    const antes = botones(/./).length;
    const enServidor = servidor.ventas().length;
    abrir.mockImplementation((url: string) =>
      Promise.reject(new Error(`Could not open URL '${url}': No Activity found to handle Intent`)),
    );
    await pulsar(nombre);
    await seLee(NO_SE_ABRIO, QUE_REVISAR);
    expect(abiertos()).toHaveLength(1);
    expect(app.getPathname()).toBe(donde);
    expect(botones(/./)).toHaveLength(antes);
    expect(servidor.ventas()).toHaveLength(enServidor);
    expect(apagado(nombre)).toBe(false);
    expect(leido()).not.toMatch(/wa\.me|Could not open|Intent/);
    expect(loEscrito().filter((t) => DE_ELLA.test(t))).toEqual([]);

    // Se puede probar otra vez en el acto, y el aviso se va.
    abrir.mockResolvedValue(true);
    await pulsar(nombre);
    expect(abiertos()).toHaveLength(2);
    noDice(NO_SE_ABRIO, QUE_REVISAR);
  });

  it('sin fallo no se dice nada', async () => {
    await cuentaDe(CON_DEUDA);
    await pulsar(RECORDAR);
    noDice(NO_SE_ABRIO, QUE_REVISAR);
    expect(screen.queryByRole('alert')).toBeNull();
  });
});

// ---------------------------------------------------------------- CA-10

describe('CA-10 · sin internet', () => {
  it('«Venta lista»: apagado, con su motivo, y se enciende solo', async () => {
    const app = await fiandoCo01(servidor);
    await elegir(persona('Sra. Carmen'));
    servidor.cortado = true;
    await pulsar('Fiar S/ 17.00 a Sra. Carmen');
    await avanzar(3500);
    expect(apagado(ENVIAR)).toBe(true);
    dice(SIN_INTERNET);
    await toqueSeco(await boton(ENVIAR));
    await avanzar(300);
    expect(abiertos()).toEqual([]);
    expect(app.getPathname()).toBe('/venta-lista');
    await vuelveLaSenal(servidor);
    expect(apagado(ENVIAR)).toBe(false);
    noDice(SIN_INTERNET);
  });

  it('«Venta»: apagado, con su motivo, y se enciende solo', async () => {
    await abrirVenta(CASOS[0]!);
    servidor.cortado = true;
    await avanzar(31_000);
    expect(apagado(ENVIAR)).toBe(true);
    dice(SIN_INTERNET, 'Necesitas internet para anular.');
    await toqueSeco(await boton(ENVIAR));
    await avanzar(300);
    expect(abiertos()).toEqual([]);
    await vuelveLaSenal(servidor);
    expect(apagado(ENVIAR)).toBe(false);
    noDice(SIN_INTERNET);
  });

  it('«Cuenta»: apagado, «Necesita internet», y se enciende solo', async () => {
    await sinInternetDesdeAyer(servidor, { ruta: `/cuenta/${CARMEN.id}` });
    await seLee('Te debe');
    expect(apagado(RECORDAR)).toBe(true);
    dice('Necesita internet');
    await toqueSeco(await boton(RECORDAR));
    await avanzar(300);
    expect(abiertos()).toEqual([]);
    noDice(PREGUNTA);
    await vuelveLaSenal(servidor);
    expect(apagado(RECORDAR)).toBe(false);
    noDice('Necesita internet');
  });
});
