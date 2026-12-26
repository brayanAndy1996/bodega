// CA-22 (spec 014; contrato/valores.md, «Textos en la app», «Cada motivo»): lo que dice cada motivo, letra
// por letra. Todo se mira el 23 de diciembre de 2026 a las 10:45 a. m. en Lima.
import type { Motivo, VentaMarcada } from '@mi-bodega/cliente';

import { conEspacioComun } from '../acceso/tests/apoyo';
import { EL_23 } from '../acceso/tests/celulares';
import {
  ANTES_DEL_CIERRE,
  comoLlega,
  DESCONOCIDO,
  elPorQue,
  enLima,
  HORA_CORREGIDA,
  LLEGO_TRAS_CONTAR,
  PRECIO_DISTINTO,
  TOTAL_DISTINTO,
  TRAS_UN_CIERRE,
  unaMarcada,
} from './tests/marcadas';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

beforeEach(() => {
  jest.useFakeTimers();
  jest.setSystemTime(EL_23);
});
afterEach(() => jest.useRealTimers());

const crudos = (motivos: Motivo[], venta: Partial<VentaMarcada['venta']> = {}) =>
  elPorQue()(comoLlega(unaMarcada(1, { total: 1700, ...venta }, motivos)));
const textos = (...que: Parameters<typeof crudos>) => crudos(...que).map(conEspacioComun);

type Precio = Extract<Motivo, { motivo: 'precio_distinto' }>;
type Forma = Extract<Motivo, { motivo: 'forma_cambiada' }>;
type Contado = Extract<Motivo, { motivo: 'llego_tras_contar' }>;

const LECHE: Precio['productos'][number] = {
  nombre: 'Leche Gloria 400 g',
  se_vende_por: 'unidad',
  cobrado: 50,
  catalogo: 450,
};
const PAPA: Precio['productos'][number] = {
  nombre: 'Papa amarilla',
  se_vende_por: 'kilo',
  cobrado: 350,
  catalogo: 400,
};
const GASEOSA: Precio['productos'][number] = {
  nombre: 'Gaseosa 500 ml',
  se_vende_por: 'unidad',
  cobrado: 250,
  catalogo: 300,
};
const precio = (productos: Precio['productos'], mas = 0): Motivo => ({
  motivo: 'precio_distinto',
  productos,
  mas,
});
const PAN_POR_UNIDAD: Forma['productos'][number] = {
  nombre: 'Pan francés',
  se_vendio_por: 'unidad',
};
const PAPA_POR_KILO: Forma['productos'][number] = {
  nombre: 'Papa amarilla',
  se_vendio_por: 'kilo',
};
const QUESO_POR_KILO: Forma['productos'][number] = {
  nombre: 'Queso fresco',
  se_vendio_por: 'kilo',
};
const forma = (productos: Forma['productos'], mas = 0): Motivo => ({
  motivo: 'forma_cambiada',
  productos,
  mas,
});
const DOS_LECHES: Contado['productos'][number] = {
  nombre: 'Leche Gloria 400 g',
  se_vende_por: 'unidad',
  cantidad: 2,
};
const TRES_GASEOSAS: Contado['productos'][number] = {
  nombre: 'Gaseosa 500 ml',
  se_vende_por: 'unidad',
  cantidad: 3,
};
const DOS_SOLES_DE_PAPA: Contado['productos'][number] = {
  nombre: 'Papa amarilla',
  se_vende_por: 'kilo',
  cantidad: 571,
};
const contado = (productos: Contado['productos'], mas = 0): Motivo => ({
  motivo: 'llego_tras_contar',
  productos,
  mas,
});

const SE_HIZO = 'Se hizo antes de que contaras y llegó después: restó ';
const SI_NO_ESTABAN = ' Si al contar ya no estaban, corrige el stock.';
const NO_SE_RESTO = ', pero no se restó del stock. ';
const CUENTA = 'El celular dijo S/ 1.00 y la cuenta da S/ 17.00. En tus cuentas vale S/ 17.00.';

const ANULADA = { anulada: true };
const FIADO = { medio: 'fiado' as const };

describe('CA-22 · cada motivo, letra por letra', () => {
  it.each<[string, Motivo, Partial<VentaMarcada['venta']>, string]>([
    [
      'tras un cierre, después',
      TRAS_UN_CIERRE,
      {},
      'Se hizo después de cerrarse la sesión de ese celular, que fue ayer, 6:00 p. m. Si no la conoces, anúlala.',
    ],
    [
      'tras un cierre, después y anulada',
      TRAS_UN_CIERRE,
      ANULADA,
      'Se hizo después de cerrarse la sesión de ese celular, que fue ayer, 6:00 p. m.',
    ],
    [
      'tras un cierre, antes',
      ANTES_DEL_CIERRE,
      {},
      'Llegó de un celular al que le quitaste el acceso ayer, 6:00 p. m. Según ese celular, se hizo antes. Si no la conoces, anúlala.',
    ],
    [
      'tras un cierre, antes y anulada',
      ANTES_DEL_CIERRE,
      ANULADA,
      'Llegó de un celular al que le quitaste el acceso ayer, 6:00 p. m. Según ese celular, se hizo antes.',
    ],
    [
      'la hora corregida',
      HORA_CORREGIDA,
      {},
      'La hora de ese celular estaba mal: decía 20 de diciembre de 2028, 10:42 a. m. La app puso hoy, 10:42 a. m.',
    ],
    [
      'la hora corregida de una de ayer: la que puso la app es la de la venta',
      { motivo: 'hora_corregida', hora_celular: 18_000_000 },
      { hora: enLima('2026-12-22T08:00') },
      'La hora de ese celular estaba mal: decía 1 de enero de 1970, 12:00 a. m. La app puso ayer, 8:00 a. m.',
    ],
    ['el total distinto', TOTAL_DISTINTO, {}, CUENTA],
    [
      'el total distinto, anulada',
      TOTAL_DISTINTO,
      ANULADA,
      `${CUENTA} Al anularla, la app dijo devolver S/ 17.00.`,
    ],
    ['el total distinto, un fiado', TOTAL_DISTINTO, FIADO, CUENTA],
    [
      'el total distinto, un fiado anulado',
      TOTAL_DISTINTO,
      { ...FIADO, ...ANULADA },
      `${CUENTA} Al anularla, se restaron S/ 17.00 de su deuda.`,
    ],
    [
      'el precio distinto, por unidad',
      precio([LECHE]),
      {},
      'Se cobró Leche Gloria 400 g a S/ 0.50 y en tu lista estaba a S/ 4.50.',
    ],
    [
      'el precio distinto, por kilo',
      PRECIO_DISTINTO,
      {},
      'Se cobró Papa amarilla a S/ 3.50 el kilo y en tu lista estaba a S/ 4.00.',
    ],
    [
      'el precio distinto, fiado',
      precio([LECHE]),
      FIADO,
      'Se fió Leche Gloria 400 g a S/ 0.50 y en tu lista estaba a S/ 4.50.',
    ],
    [
      'el precio distinto, dos productos',
      precio([LECHE, PAPA]),
      {},
      'Se cobró Leche Gloria 400 g a S/ 0.50 y en tu lista estaba a S/ 4.50. Se cobró Papa amarilla a S/ 3.50 el kilo y en tu lista estaba a S/ 4.00.',
    ],
    [
      'el precio distinto, tres y 1 más',
      precio([LECHE, GASEOSA, PAPA], 1),
      {},
      'Se cobró Leche Gloria 400 g a S/ 0.50 y en tu lista estaba a S/ 4.50. Se cobró Gaseosa 500 ml a S/ 2.50 y en tu lista estaba a S/ 3.00. Se cobró Papa amarilla a S/ 3.50 el kilo y en tu lista estaba a S/ 4.00. Y 1 producto más.',
    ],
    [
      'el precio distinto, tres y 2 más, fiado',
      precio([LECHE, GASEOSA, PAPA], 2),
      FIADO,
      'Se fió Leche Gloria 400 g a S/ 0.50 y en tu lista estaba a S/ 4.50. Se fió Gaseosa 500 ml a S/ 2.50 y en tu lista estaba a S/ 3.00. Se fió Papa amarilla a S/ 3.50 el kilo y en tu lista estaba a S/ 4.00. Y 2 productos más.',
    ],
    [
      'la forma cambiada',
      forma([PAN_POR_UNIDAD]),
      {},
      `Pan francés se vendió por unidad cuando ya se vendía por kilo. Se cobró${NO_SE_RESTO}Cuéntalo.`,
    ],
    [
      'la forma cambiada al revés, fiado',
      forma([PAPA_POR_KILO]),
      FIADO,
      `Papa amarilla se vendió por kilo cuando ya se vendía por unidad. Se fió${NO_SE_RESTO}Cuéntalo.`,
    ],
    [
      'la forma cambiada, dos productos: cobrar y contar, una vez al final',
      forma([PAN_POR_UNIDAD, PAPA_POR_KILO]),
      {},
      `Pan francés se vendió por unidad cuando ya se vendía por kilo. Papa amarilla se vendió por kilo cuando ya se vendía por unidad. Se cobró${NO_SE_RESTO}Cuéntalos.`,
    ],
    [
      'la forma cambiada, tres y 2 más',
      forma([PAN_POR_UNIDAD, PAPA_POR_KILO, QUESO_POR_KILO], 2),
      {},
      `Pan francés se vendió por unidad cuando ya se vendía por kilo. Papa amarilla se vendió por kilo cuando ya se vendía por unidad. Queso fresco se vendió por kilo cuando ya se vendía por unidad. Y 2 productos más. Se cobró${NO_SE_RESTO}Cuéntalos.`,
    ],
    [
      'llegó tras contar',
      LLEGO_TRAS_CONTAR,
      {},
      `${SE_HIZO}2 de Leche Gloria 400 g.${SI_NO_ESTABAN}`,
    ],
    [
      'llegó tras contar, anulada',
      LLEGO_TRAS_CONTAR,
      ANULADA,
      `${SE_HIZO}2 de Leche Gloria 400 g. Ya está anulada.`,
    ],
    [
      'llegó tras contar, dos productos y uno por kilo',
      contado([DOS_LECHES, DOS_SOLES_DE_PAPA]),
      {},
      `${SE_HIZO}2 de Leche Gloria 400 g y 0.571 kg de Papa amarilla.${SI_NO_ESTABAN}`,
    ],
    [
      'llegó tras contar, tres',
      contado([DOS_LECHES, TRES_GASEOSAS, DOS_SOLES_DE_PAPA]),
      {},
      `${SE_HIZO}2 de Leche Gloria 400 g, 3 de Gaseosa 500 ml y 0.571 kg de Papa amarilla.${SI_NO_ESTABAN}`,
    ],
    [
      'llegó tras contar, tres y 1 más',
      contado([DOS_LECHES, TRES_GASEOSAS, DOS_SOLES_DE_PAPA], 1),
      {},
      `${SE_HIZO}2 de Leche Gloria 400 g, 3 de Gaseosa 500 ml, 0.571 kg de Papa amarilla y 1 producto más.${SI_NO_ESTABAN}`,
    ],
    [
      'llegó tras contar, tres y 2 más, anulada',
      contado([DOS_LECHES, TRES_GASEOSAS, DOS_SOLES_DE_PAPA], 2),
      ANULADA,
      `${SE_HIZO}2 de Leche Gloria 400 g, 3 de Gaseosa 500 ml, 0.571 kg de Papa amarilla y 2 productos más. Ya está anulada.`,
    ],
    [
      'uno que la app no conoce',
      DESCONOCIDO,
      {},
      'Revísala: la app no sabe decir por qué. Actualiza la app.',
    ],
  ])('%s', (_, motivo, venta, texto) => {
    expect(textos([motivo], venta)).toEqual([texto]);
  });

  it('un cierre de otro día dice la fecha, con «el»', () => {
    const cierre = enLima('2026-12-20T18:00');
    expect(
      textos([
        { motivo: 'tras_un_cierre', cierre, despues: true },
        { motivo: 'tras_un_cierre', cierre, despues: false },
      ]),
    ).toEqual([
      'Se hizo después de cerrarse la sesión de ese celular, que fue el 20 de diciembre, 6:00 p. m. Si no la conoces, anúlala.',
      'Llegó de un celular al que le quitaste el acceso el 20 de diciembre, 6:00 p. m. Según ese celular, se hizo antes. Si no la conoces, anúlala.',
    ]);
  });

  it('la hora que puso la app, de otro día, también lleva «el»; la del celular, no', () => {
    expect(textos([HORA_CORREGIDA], { hora: enLima('2026-12-20T08:00') })).toEqual([
      'La hora de ese celular estaba mal: decía 20 de diciembre de 2028, 10:42 a. m. La app puso el 20 de diciembre, 8:00 a. m.',
    ]);
  });

  it('uno por motivo y en el mismo orden, también con uno desconocido en medio', () => {
    const todos = [
      TRAS_UN_CIERRE,
      HORA_CORREGIDA,
      TOTAL_DISTINTO,
      PRECIO_DISTINTO,
      DESCONOCIDO,
      LLEGO_TRAS_CONTAR,
    ];
    expect(textos(todos).map((t) => t.slice(0, 15))).toEqual([
      'Se hizo después',
      'La hora de ese ',
      'El celular dijo',
      'Se cobró Papa a',
      'Revísala: la ap',
      'Se hizo antes d',
    ]);
  });

  it('ni un monto ni una hora se pueden partir en dos renglones', () => {
    const juntos = crudos([
      TRAS_UN_CIERRE,
      ANTES_DEL_CIERRE,
      HORA_CORREGIDA,
      TOTAL_DISTINTO,
      precio([LECHE, PAPA]),
    ]).join(' ');
    expect(juntos).toMatch(/S\/\u00a0/);
    expect(juntos).not.toMatch(/S\/ \d|\d:\d\d [ap]\.|[ap]\. m\./);
  });
});
