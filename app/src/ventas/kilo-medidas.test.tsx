// Las hojas y lo que va por kilo (spec 008, «Se mantienen los límites»; spec 007, CA-21 y
// plan.md, «Pantallas»): tocables de 48, letra de 14, contraste 4.5, todo con nombre y ningún
// monto ni peso partido, en un celular de 390 × 844 y en uno de 360 × 640. Y en el chico, con el
// teclado abierto, la casilla, el resultado y el botón a la vista.
import { act, screen } from 'expo-router/testing-library';
import { DeviceEventEmitter, Dimensions } from 'react-native';

import {
  avanzar,
  letrasChicas,
  montosQueSeCortan,
  nombresTocables,
  prepararCelular,
  tocablesChicos,
} from '../acceso/tests/apoyo';
import { contrasteBajo } from '../productos/tests/pantallas';
import { seEscondePor } from './tests/alturas';
import {
  AGREGAR,
  BODEGA_KILO,
  casilla,
  COBRAR_OTRO,
  guardar,
  GUARDAR,
  MONTO,
  OTRO_MONTO,
  PAPA_P,
  peso,
  PESO,
  pesosQueSeCortan,
  porPeso,
  QUESO_P,
  soles,
  teclear,
} from './tests/hojas';
import {
  abrirInicio,
  agregar,
  boton,
  elegir,
  escanear,
  irAEscanear,
  irAVenta,
  pulsar,
  seLee,
  venderDeTodo,
} from './tests/pantallas';
import { LECHE, pesa, por } from './tests/ventas';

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

const inicio = () => abrirInicio(servidor, BODEGA_KILO);
async function hojaDePapa() {
  await inicio();
  await pulsar(agregar('Papa amarilla'));
  await casilla(MONTO);
}
async function ventaConTodo() {
  await inicio();
  await venderDeTodo(
    [LECHE, 1],
    ['a', PAPA_P, pesa(2000)],
    ['b', PAPA_P, pesa(1250)],
    ['q', QUESO_P, por(500)],
    ['o', 150],
  );
  await irAVenta();
}

const PANTALLAS: [string, () => Promise<unknown>][] = [
  [
    '02d Inicio con pesadas y «Otro monto»',
    async () => {
      await inicio();
      await venderDeTodo(['a', PAPA_P, pesa(500)]);
      await avanzar(300);
      await boton(OTRO_MONTO);
    },
  ],
  [
    '04b por monto',
    async () => {
      await hojaDePapa();
      await elegir(soles('S/ 2'));
      await seLee('Pesa 0.571 kg');
    },
  ],
  [
    '04b por peso',
    async () => {
      await hojaDePapa();
      await porPeso();
      await elegir(peso('1 kilo'));
      await elegir(peso('¼ kilo'));
    },
  ],
  [
    '04b la pregunta de «677»',
    async () => {
      await hojaDePapa();
      await porPeso();
      await teclear(PESO, '677');
      await elegir(/^677 gramos ·/);
    },
  ],
  [
    '04b con un aviso',
    async () => {
      await hojaDePapa();
      await porPeso();
      await teclear(PESO, '0.001');
      await guardar();
      await seLee('saldría S/ 0.00');
    },
  ],
  [
    '04b cambiando una línea',
    async () => {
      await ventaConTodo();
      await pulsar(/^Cambiar Papa amarilla, 1\.25\skg/);
      await boton(GUARDAR);
    },
  ],
  [
    '04c Otro monto',
    async () => {
      await inicio();
      await pulsar(OTRO_MONTO);
      await teclear(COBRAR_OTRO, '1.50');
    },
  ],
  [
    '03f Escanear tras agregar',
    async () => {
      await inicio();
      await irAEscanear();
      await venderDeTodo(['o', 150], [LECHE, 1]);
      await escanear(PAPA_P);
      await elegir(soles('S/ 2'));
      await guardar();
      await seLee('Va S/ 2.00');
    },
  ],
  [
    '05c Venta actual con aviso de stock',
    async () => {
      await ventaConTodo();
      await seLee('quedan 2.5 kg');
    },
  ],
  [
    '05c con avisos de precio y de forma',
    async () => {
      await ventaConTodo();
      servidor.otroCelular({ id: PAPA_P.id, precio: 400 });
      servidor.otroCelular({ id: QUESO_P.id, se_vende_por: 'unidad' });
      await avanzar(31_000);
      await seLee('Ahora cuesta', 'Ahora se vende por unidad');
    },
  ],
];

const TAMANOS = [
  [390, 844],
  [360, 640],
] as const;

describe.each(TAMANOS)('en %i × %i', (width, height) => {
  const antes = Dimensions.get('window');
  beforeEach(() => Dimensions.set({ window: { ...antes, width, height } }));
  afterEach(() => Dimensions.set({ window: antes }));

  it.each(PANTALLAS)(
    '%s: 48, letra 14, contraste 4.5, nombres, montos y pesos enteros',
    async (_, abrir) => {
      await abrir();
      await avanzar(300);
      const nombres = nombresTocables();
      expect(nombres.length).toBeGreaterThan(0);
      expect(nombres.filter((n) => !n)).toEqual([]);
      expect(tocablesChicos()).toEqual([]);
      expect(letrasChicas()).toEqual([]);
      expect(contrasteBajo()).toEqual([]);
      expect(montosQueSeCortan()).toEqual([]);
      expect(pesosQueSeCortan()).toEqual([]);
    },
  );
});

describe('plan.md · en 360 × 640 con el teclado abierto', () => {
  const antes = Dimensions.get('window');
  /** Lo que le quita un teclado de números a un celular de 640 de alto. */
  const TECLADO = 240;
  beforeEach(() => Dimensions.set({ window: { ...antes, width: 360, height: 640 } }));
  afterEach(() => Dimensions.set({ window: antes }));

  async function abrirTeclado() {
    await act(() => {
      Dimensions.set({ window: { ...antes, width: 360, height: 640 - TECLADO } });
      DeviceEventEmitter.emit('keyboardDidShow', {
        endCoordinates: { screenX: 0, screenY: 640 - TECLADO, width: 360, height: TECLADO },
      });
    });
    await avanzar(300);
  }

  const seVen = async (etiqueta: string, resultado: string | RegExp | null) => {
    const elementos = [await casilla(etiqueta), await boton(AGREGAR)];
    if (resultado) elementos.push(screen.getByText(resultado));
    expect(elementos.map(seEscondePor)).toEqual(elementos.map(() => 0));
  };

  it('por monto: la casilla, «Pesa 0.571 kg» y el botón', async () => {
    await hojaDePapa();
    await teclear(MONTO, '2');
    await abrirTeclado();
    await seVen(MONTO, /^Pesa\s0\.571\skg$/);
  });

  it('por peso: la casilla, lo que se entendió y el botón', async () => {
    await hojaDePapa();
    await porPeso();
    await teclear(PESO, '1.25');
    await abrirTeclado();
    await seVen(PESO, /^1 kilo y 250 gramos · S\/\s4\.38$/);
  });

  it('«Otro monto»: la casilla y el botón', async () => {
    await inicio();
    await pulsar(OTRO_MONTO);
    await teclear(COBRAR_OTRO, '2');
    await abrirTeclado();
    await seVen(COBRAR_OTRO, null);
  });
});
