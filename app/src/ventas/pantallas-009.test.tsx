// Las pantallas de la 009 (se mantienen CA-15 de la 002 y RNF-09): tocables de 48, letra de 14,
// contraste 4.5, todo lo que se toca con nombre y ningún monto partido, en un celular de
// 390 × 844 y en uno de 360 × 640.
import { Dimensions } from 'react-native';

import {
  avanzar,
  letrasChicas,
  montosQueSeCortan,
  nombresTocables,
  prepararCelular,
  tocablesChicos,
} from '../acceso/tests/apoyo';
import { contrasteBajo } from '../productos/tests/pantallas';
import { abrirRuta, hasta, hayBoton, TEXTO_009 as T } from './tests/anular';
import { escribirVentasDeLa006, idDeVenta, ventaDeLa008 } from './tests/archivos';
import { DIA_MS, MINUTO, yaVendida } from './tests/hechas';
import {
  abrirInicio,
  cerrar,
  cobrando,
  confirmar,
  HOY,
  pulsar,
  seLee,
} from './tests/pantallas';
import {
  CO_01,
  CO_01_COMPLETO,
  efectivo,
  irA,
  LECHE,
  PAN,
  PAPA_3,
  pesa,
  TIENDA_POR_KILO,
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
const papa = () =>
  yaVendida(servidor, 2, 230, [['a', PAPA_3, pesa(677)]], {
    pago: efectivo(500),
    hora: HOY - 2 * MINUTO,
  });
async function venta(id: string) {
  await abrirRuta(servidor, `/ventas/${id}`);
  await seLee('Cobraste');
}
async function preguntar(id: string) {
  await venta(id);
  await pulsar('Anular venta');
  await hasta(() => hayBoton('Sí, anular'));
  await avanzar(700);
}
async function ventaLista() {
  await abrirInicio(servidor, TIENDA_POR_KILO);
  await cobrando(...CO_01);
}

const PANTALLAS: [string, () => Promise<unknown>][] = [
  [
    '25 con una anulada y una por enviar',
    async () => {
      coOne();
      servidor.otroCelularAnula(papa());
      const cola = ventaDeLa008(9, 1700, CO_01_COMPLETO, { hora: HOY - MINUTO });
      escribirVentasDeLa006({ cola: [cola] });
      servidor.trabadas.add(cola.id);
      await abrirRuta(servidor, '/ventas');
      await seLee('1 anulada', 'Falta enviar');
    },
  ],
  [
    '25 sin internet',
    async () => {
      servidor.cortado = true;
      await abrirRuta(servidor, '/ventas');
      await seLee(T.ventasSinInternet);
    },
  ],
  [
    '25 vacía',
    async () => {
      await abrirRuta(servidor, '/ventas');
      await seLee(T.hoyVacio);
    },
  ],
  ['26 con redondeo', () => venta(papa())],
  [
    '26 la pregunta, de ayer, con uno contado y otro que no vuelve',
    async () => {
      const id = coOne(HOY - DIA_MS);
      servidor.otroCelularCuenta(LECHE.id, 20);
      servidor.otroCelular({ id: PAN.id, se_vende_por: 'kilo' });
      await preguntar(id);
    },
  ],
  [
    '26 recién anulada',
    async () => {
      await preguntar(papa());
      await pulsar('Sí, anular');
      await seLee('Venta anulada');
    },
  ],
  [
    '26 anulada de antes',
    async () => {
      const id = papa();
      servidor.otroCelularAnula(id);
      await venta(id);
    },
  ],
  [
    '26 por enviar',
    async () => {
      servidor.cortado = true;
      escribirVentasDeLa006({
        cola: [ventaDeLa008(9, 1700, CO_01_COMPLETO, { hora: HOY - MINUTO })],
      });
      await abrirRuta(servidor, `/ventas/${idDeVenta(9)}`);
      await avanzar(4000);
      await seLee('todavía no llegó');
    },
  ],
  [
    '08d con «Anular venta»',
    async () => {
      await ventaLista();
      await confirmar();
      await seLee('Anular venta');
    },
  ],
  [
    '08d sin internet',
    async () => {
      await ventaLista();
      servidor.cortado = true;
      await confirmar();
      // 012: una sola línea para WhatsApp y «Anular venta».
      await seLee('Anular venta', 'WhatsApp y anular necesitan internet');
    },
  ],
  [
    '02e con la última anulada',
    async () => {
      await ventaLista();
      await confirmar();
      await pulsar('Anular venta');
      await hasta(() => hayBoton('Sí, anular'));
      await avanzar(700);
      await pulsar('Sí, anular');
      await pulsar('Listo');
      await seLee('Última venta', 'Anulada');
    },
  ],
  [
    '02e sin venta de hoy',
    async () => {
      await abrirInicio(servidor, TIENDA_POR_KILO);
      await seLee('Ver ventas');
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
  afterEach(async () => {
    Dimensions.set({ window: antes });
    await cerrar();
  });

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
