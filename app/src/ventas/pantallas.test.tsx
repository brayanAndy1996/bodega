// Las pantallas de vender (spec 006, CA-29; se mantienen CA-15 de la 002 y RNF-09): tocables de
// 48, letra de 14, contraste 4.5, todo lo que se toca con nombre y ningún monto partido, en un
// celular de 390 × 844 y en uno de 360 × 640.
import { Dimensions } from 'react-native';

import {
  avanzar,
  escribir,
  letrasChicas,
  montosQueSeCortan,
  nombresTocables,
  prepararCelular,
  tocablesChicos,
} from '../acceso/tests/apoyo';
import { contrasteBajo } from '../productos/tests/pantallas';
import {
  abrirInicio,
  billete,
  CARAMELO,
  cerrar,
  arrancar,
  cobrando,
  confirmar,
  elegir,
  escanear,
  HOY,
  HUEVO,
  irAEscanear,
  irAVenta,
  OTRO,
  pulsar,
  reiniciar,
  seLee,
  vender,
  YAPE_PLIN,
} from './tests/pantallas';
import { CO_01, GASEOSA, LECHE, PAN, PAPA, TIENDA, TRES_HORAS, VELA } from './tests/ventas';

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

const LISTA = [...TIENDA, HUEVO, CARAMELO];
const inicio = () => abrirInicio(servidor, LISTA);

const PANTALLAS: [string, () => Promise<unknown>][] = [
  ['02b sin venta', inicio],
  [
    '02b con una venta hecha y otra a medias',
    async () => {
      await inicio();
      await cobrando(...CO_01);
      await elegir(billete('S/ 20'));
      await confirmar();
      await pulsar('Volver al inicio');
      await vender([PAN, 5], [HUEVO, 2]);
      await seLee('Última venta', 'Ver venta');
    },
  ],
  [
    '02b buscando, con uno por kilo',
    async () => {
      await inicio();
      await vender([PAN, 5]);
      await escribir('Buscar por nombre o código', 'pa');
      await pulsar(/Papa amarilla/);
    },
  ],
  [
    '02b sin internet',
    async () => {
      await inicio();
      await vender([PAN, 5]);
      await cerrar();
      servidor.cortado = true;
      await arrancar();
      await avanzar(1000);
    },
  ],
  [
    '02b la pregunta',
    async () => {
      await inicio();
      await vender(...CO_01);
      await reiniciar(HOY + TRES_HORAS + 1000);
    },
  ],
  [
    '03d entró, con su aviso',
    async () => {
      await abrirInicio(servidor, [LECHE, PAN, { ...GASEOSA, stock: 0 }]);
      await irAEscanear();
      for (const p of [LECHE, PAN, GASEOSA]) await escanear(p);
      await seLee('no queda ninguno');
    },
  ],
  [
    '03d no existe',
    async () => {
      await inicio();
      await irAEscanear();
      await escanear(LECHE);
      await escanear({ codigo: '7750182002837' });
      await seLee('No está en tus productos');
    },
  ],
  [
    '03d por kilo',
    async () => {
      await inicio();
      await irAEscanear();
      await escanear(PAPA);
    },
  ],
  [
    '05b con avisos',
    async () => {
      await inicio();
      await vender([LECHE, 1], [GASEOSA, 30], [PAN, 5]);
      await irAVenta();
      servidor.otroCelular({ id: LECHE.id, precio: 500 });
      servidor.otroCelular({ id: PAN.id, se_vende_por: 'kilo' });
      await avanzar(31_000);
      await seLee('Ahora cuesta', 'Ahora se vende por kilo', 'Puedes venderlo igual');
    },
  ],
  [
    '05b vaciar',
    async () => {
      await inicio();
      await vender(...CO_01);
      await irAVenta();
      await pulsar('Vaciar');
    },
  ],
  [
    '05b vacía',
    async () => {
      await inicio();
      await vender([VELA, 1]);
      await irAVenta();
      await pulsar(`Quitar ${VELA.nombre}`);
    },
  ],
  [
    '06b con un billete',
    async () => {
      await inicio();
      await cobrando(...CO_01);
      await elegir(billete('S/ 20'));
    },
  ],
  [
    '06b con redondeo',
    async () => {
      await inicio();
      await cobrando([CARAMELO, 1]);
    },
  ],
  [
    '06b falta',
    async () => {
      await inicio();
      await cobrando(...CO_01);
      await elegir(OTRO);
      await escribir('¿Cuánto te da?', '12');
    },
  ],
  [
    '06b Yape',
    async () => {
      await inicio();
      await cobrando(...CO_01);
      await elegir(YAPE_PLIN);
    },
  ],
  [
    '08b con vuelto',
    async () => {
      await inicio();
      await cobrando(...CO_01);
      await elegir(billete('S/ 20'));
      await confirmar();
    },
  ],
  [
    '08b sin internet y con redondeo',
    async () => {
      await inicio();
      await cobrando([CARAMELO, 1]);
      servidor.cortado = true;
      await confirmar();
      await seLee('Guardada en tu celular');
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
    '%s: 48, letra 14, contraste 4.5, nombres y montos enteros',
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
    },
  );
});
