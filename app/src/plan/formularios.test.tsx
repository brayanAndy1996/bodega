// Los formularios en «Solo ver» (spec 022, CA-14 y CA-19; contrato/valores.md, «La app en «Solo ver»»;
// docs/diseno 11h): abiertos desde antes, abiertos por un enlace, y el 403 que llega cuando el celular todavía no
// lo sabía. Lo escrito nunca se pierde.
import { fireEvent } from 'expo-router/testing-library';
import { Keyboard } from 'react-native';

import {
  avanzar,
  type CualOperacion,
  escribir,
  escrito,
  MENSAJE,
  prepararCelular,
} from '../acceso/tests/apoyo';
import { AL_DIA, VENCIDA } from '../acceso/tests/plan';
import { CARMEN, CLIENTES } from '../clientes/tests/clientes';
import { losGastos, preguntar } from '../gastos/tests/apoyo';
import { cerrarApp } from '../productos/tests/catalogo';
import { elegir } from '../productos/tests/pantallas';
import { noDice } from '../ventas/tests/anular';
import { yaVendida } from '../ventas/tests/hechas';
import { boton, HOY, pulsar, seLee } from '../ventas/tests/pantallas';
import { apagado, idDeVenta } from '../ventas/tests/sin-senal';
import { efectivo, irA, LECHE } from '../ventas/tests/ventas';
import { abrir, abrirVencida, abrirVencidaSinInternet, enterarse, T } from './tests/apoyo';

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
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

type Formulario = {
  ruta: string;
  /** Si no se abre con su dirección. */
  llegar?: () => Promise<unknown>;
  /** `[casilla, lo que se escribe]`. */
  casillas: [string, string][];
  despues?: () => Promise<unknown>;
  guardar: string;
  operacion: CualOperacion;
  /** Lo que diría sin internet si no estuviera en «Solo ver». */
  sinInternet: string;
};

const FORMULARIOS: Record<string, Formulario> = {
  'Producto nuevo': {
    ruta: '/producto/nuevo',
    casillas: [
      ['Nombre', 'Café inventado'],
      ['Precio de venta', '8.50'],
    ],
    guardar: 'Guardar producto',
    operacion: 'guardar_producto_dueno',
    sinInternet: 'Necesitas internet para guardar.',
  },
  'Editar producto': {
    ruta: `/editar/${LECHE.id}`,
    casillas: [['Nombre', 'Leche inventada nueva']],
    guardar: 'Guardar producto',
    operacion: 'guardar_producto_dueno',
    sinInternet: 'Necesitas internet para guardar.',
  },
  'Llegó mercadería': {
    ruta: `/llegada/${LECHE.id}`,
    casillas: [['¿Cuánto llegó?', '6']],
    guardar: 'Sumar 6 al stock',
    operacion: 'recibir_mercaderia_dueno',
    sinInternet: 'Necesitas internet para guardar.',
  },
  'Corregir el stock': {
    ruta: `/corregir/${LECHE.id}`,
    casillas: [['¿Cuánto hay de verdad?', '20']],
    despues: () => elegir('Conté y no coincidía'),
    guardar: 'Guardar: hay 20',
    operacion: 'corregir_stock',
    sinInternet: 'Necesitas internet para guardar.',
  },
  'Cliente nuevo': {
    ruta: '/cliente/nuevo',
    casillas: [
      ['¿Cómo se llama?', 'Vecina inventada'],
      ['Celular (opcional)', '900000003'],
    ],
    guardar: 'Guardar cliente',
    operacion: 'crear_cliente',
    sinInternet: 'Necesitas internet para guardar un cliente.',
  },
  'Corregir cliente': {
    ruta: `/cliente/${CARMEN.id}`,
    casillas: [['¿Cómo se llama?', 'Sra. Carmen del 201']],
    guardar: 'Guardar cambios',
    operacion: 'corregir_cliente',
    sinInternet: 'Necesitas internet para guardar un cliente.',
  },
  'Registrar pago': {
    ruta: `/pagar/${CARMEN.id}`,
    casillas: [['o escribe una parte', '10']],
    guardar: 'Anotar pago de S/ 10.00',
    operacion: 'registrar_pago',
    sinInternet: 'Necesitas internet para anotar un pago.',
  },
};
/** Va encima de «Gastos y compras»: no tiene dirección propia. */
const GASTO: Formulario = {
  ruta: '/gastos',
  llegar: () => pulsar('Anotar gasto'),
  casillas: [
    ['¿En qué gastaste?', 'Hielo'],
    ['¿Cuánto?', '5'],
  ],
  guardar: 'Anotar gasto de S/ 5.00',
  operacion: 'anotar_gasto',
  sinInternet: 'Necesita internet',
};

async function llenar({ casillas, despues }: Formulario) {
  for (const [casilla, texto] of casillas) await escribir(casilla, texto);
  await despues?.();
  await avanzar(100);
}
async function sigueLoEscrito({ casillas }: Formulario) {
  for (const [casilla, texto] of casillas) {
    expect([casilla, await escrito(casilla)]).toEqual([casilla, texto]);
  }
}
const enviados = ({ operacion }: Formulario) => servidor.de(operacion).length;

beforeEach(() => {
  servidor.clientes = CLIENTES;
  servidor.gastos = losGastos();
  jest.spyOn(Keyboard, 'dismiss').mockImplementation(() => {});
});

describe.each(Object.entries({ ...FORMULARIOS, 'Anotar gasto': GASTO }))('CA-14 · %s', (_, cual) => {
  it('ya abierto: al vencer se apaga sin perder lo escrito, y al activar se guarda', async () => {
    await abrir(servidor, cual.ruta);
    await cual.llegar?.();
    await llenar(cual);
    expect(apagado(cual.guardar)).toBe(false);
    servidor.vence(VENCIDA);
    await enterarse();
    expect(apagado(cual.guardar)).toBe(true);
    await seLee(T.noSeAnota);
    await sigueLoEscrito(cual);
    await fireEvent.press(await boton(cual.guardar));
    await avanzar(300);
    expect(enviados(cual)).toBe(0);
    servidor.activan(AL_DIA);
    await enterarse();
    noDice(T.noSeAnota);
    await sigueLoEscrito(cual);
    await pulsar(cual.guardar);
    await avanzar(500);
    expect(enviados(cual)).toBe(1);
    noDice(MENSAJE.soloVer);
  });

  it('el 403 cuando el celular no lo sabía: lo dice, no pierde lo escrito y baja la lista enseguida', async () => {
    await abrir(servidor, cual.ruta);
    await cual.llegar?.();
    await llenar(cual);
    servidor.vence(VENCIDA);
    const antes = servidor.desdes().length;
    await pulsar(cual.guardar);
    await avanzar(500);
    expect(enviados(cual)).toBe(1);
    await seLee(MENSAJE.soloVer);
    await sigueLoEscrito(cual);
    // Sin esperar a los 30 segundos de siempre.
    expect(servidor.desdes().length).toBeGreaterThan(antes);
    await seLee(T.noSeAnota);
    expect(apagado(cual.guardar)).toBe(true);
    // Al activar, lo mismo que estaba escrito entra, una vez.
    servidor.activan(AL_DIA);
    await enterarse();
    await sigueLoEscrito(cual);
    await pulsar(cual.guardar);
    await avanzar(500);
    expect(enviados(cual)).toBe(2);
    noDice(MENSAJE.soloVer);
  });
});

describe.each(Object.entries(FORMULARIOS))('CA-14 · %s, por un enlace', (_, cual) => {
  it('en «Solo ver» abre con «Guardar» apagado y su línea', async () => {
    await abrirVencida(servidor, cual.ruta);
    await llenar(cual);
    expect(apagado(cual.guardar)).toBe(true);
    await seLee(T.noSeAnota);
    await sigueLoEscrito(cual);
  });

  it('sin internet, esa línea y no la otra', async () => {
    await abrirVencidaSinInternet(servidor, cual.ruta);
    await llenar(cual);
    expect(apagado(cual.guardar)).toBe(true);
    await seLee(T.noSeAnota);
    noDice(cual.sinInternet);
  });
});

describe('CA-14 · las preguntas de «Sí, …» con el 403', () => {
  /** No cambió nada, se dice por qué y se bajó la lista enseguida. */
  async function noPudo(operacion: CualOperacion, antes: number) {
    expect(servidor.de(operacion)).toHaveLength(1);
    await seLee(MENSAJE.soloVer);
    expect(servidor.desdes().length).toBeGreaterThan(antes);
  }

  it('anular una venta', async () => {
    servidor.productos = [LECHE];
    yaVendida(servidor, 1, 450, [[LECHE, 1]], { hora: HOY - 60_000, pago: efectivo(500) });
    await abrir(servidor, `/ventas/${idDeVenta(1)}`, servidor.productos as (typeof LECHE)[]);
    await pulsar('Anular venta');
    await avanzar(700);
    servidor.vence(VENCIDA);
    const antes = servidor.desdes().length;
    await pulsar('Sí, anular');
    await avanzar(500);
    await noPudo('anular_venta', antes);
    expect(servidor.anulaciones()).toEqual([]);
  });

  it('anular un pago', async () => {
    servidor.clientes = [{ ...CARMEN, deuda: 0, ultima_vez: null }];
    servidor.otroCelularFia(CARMEN.id, 2250, HOY - 7_200_000);
    servidor.otroCelularPaga(CARMEN.id, 1000, 'efectivo', HOY - 3_600_000);
    await abrir(servidor, `/cuenta/${CARMEN.id}`);
    await pulsar(/^Pagó en efectivo/);
    await pulsar('Anular pago');
    await avanzar(700);
    servidor.vence(VENCIDA);
    const antes = servidor.desdes().length;
    await pulsar('Sí, anular');
    await avanzar(500);
    await noPudo('anular_pago', antes);
    expect(servidor.cliente(CARMEN.id).deuda).toBe(1250);
  });

  it('quitar un gasto', async () => {
    await abrir(servidor, '/gastos');
    await preguntar('Bolsas');
    servidor.vence(VENCIDA);
    const antes = servidor.desdes().length;
    await pulsar('Sí, quitar');
    await avanzar(500);
    await noPudo('quitar_gasto', antes);
    expect(servidor.gastosVivos()).toContainEqual(['Bolsas', 1200, '2026-12-22']);
  });
});

it('CA-4 · un pago que entró y cuya respuesta se perdió, tocado otra vez ya en «Solo ver», cuenta una vez', async () => {
  const cual = FORMULARIOS['Registrar pago']!;
  await abrir(servidor, cual.ruta);
  await llenar(cual);
  servidor.responder('registrar_pago', 'se_pierde');
  await pulsar(cual.guardar);
  await avanzar(500);
  servidor.vence(VENCIDA);
  await pulsar(cual.guardar);
  await avanzar(500);
  noDice(MENSAJE.soloVer);
  expect(servidor.cuentas(CARMEN.id).filter((m) => m.tipo === 'pago')).toHaveLength(1);
  expect(servidor.cliente(CARMEN.id).deuda).toBe(250);
});
