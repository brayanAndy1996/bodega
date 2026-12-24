// Los límites de siempre en «Fiados», «Cuenta», «Cliente nuevo» y «Corregir» (CA-15 de la 002 y
// RNF-09): tocables de 48, letra de 14, contraste 4.5, todo lo que se toca con nombre, y ningún
// monto ni hora partidos, en 390 × 844 y en 360 × 640 (spec 010, docs/diseno 14b, 15b y 28).
import { screen } from 'expo-router/testing-library';
import { StyleSheet } from 'react-native';

import {
  avanzar,
  escribir,
  letrasChicas,
  montosQueSeCortan,
  nombresTocables,
  prepararCelular,
  tocablesChicos,
} from '../acceso/tests/apoyo';
import { cerrarApp } from '../productos/tests/catalogo';
import { contrasteBajo } from '../productos/tests/pantallas';
import { HOY, pulsar, seLee } from '../ventas/tests/pantallas';
import { CO_01_COMPLETO, irA } from '../ventas/tests/ventas';
import { ANGEL, CARMEN, CLIENTES, idDeCliente, unCliente } from './tests/clientes';
import {
  abrirEn,
  fiar,
  horasQueSeCortan,
  medidasDeSiempre,
  medirDe,
  NOMBRE,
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

const LARGO = 'Señora Maximiliana Huamanchumo del 1402B';
const cuenta = `/cuenta/${CARMEN.id}`;
const decir = async (ruta: string, ...trozos: string[]) => {
  await abrirEn(servidor, ruta);
  await seLee(...trozos);
};

const PANTALLAS: [string, () => Promise<unknown>][] = [
  ['14b', () => decir('/fiados', 'Te deben en total', 'Al día')],
  [
    '14b con un nombre largo que se repite',
    async () => {
      servidor.clientes = [
        unCliente(1, { nombre: LARGO, deuda: 9_999_999, celular: '987654321' }),
        unCliente(2, { nombre: LARGO }),
      ];
      await decir('/fiados', 'termina en 321');
    },
  ],
  [
    '14b sin internet y con un fiado por enviar',
    async () => {
      await sinInternetDesdeAyer(servidor, { ruta: '/fiados' });
      await fiar(CARMEN, ...CO_01_COMPLETO);
      await seLee('Falta enviar 1 fiado');
    },
  ],
  ['14b vacía', async () => {
    await abrirEn(servidor, '/fiados', []);
    await seLee(T.fiadosVacia);
  }],
  [
    '14b sin lista',
    async () => {
      servidor.cortado = true;
      await decir('/fiados', T.sinLista);
    },
  ],
  [
    '15b',
    async () => {
      servidor.clientes = CLIENTES;
      servidor.otroCelularFia(CARMEN.id, 1700, HOY);
      await decir(cuenta, 'Te debe', 'Se llevó fiado');
    },
  ],
  [
    '15b sin internet',
    async () => {
      await sinInternetDesdeAyer(servidor, { ruta: cuenta });
      await fiar(CARMEN, ...CO_01_COMPLETO);
      await seLee('Por enviar', T.movimientosSinInternet);
    },
  ],
  ['15b al día', () => decir(`/cuenta/${ANGEL.id}`, T.sinMovimientos)],
  ['15b no existe', () => decir(`/cuenta/${idDeCliente(99)}`, T.noExiste)],
  ['28', () => decir('/cliente/nuevo', '¿Cómo se llama?')],
  [
    '28 repetido',
    async () => {
      await decir('/cliente/nuevo', '¿Cómo se llama?');
      await escribir(NOMBRE, 'sra. carmen');
      await pulsar('Guardar cliente');
      await seLee('Ya tienes a');
    },
  ],
  [
    '28 sin internet',
    async () => {
      await sinInternetDesdeAyer(servidor, { ruta: '/cliente/nuevo' });
      await seLee(T.paraGuardar);
    },
  ],
  ['28 corregir', () => decir(`/cliente/${CARMEN.id}`, 'Corregir cliente')],
];

const TAMANOS = [
  [390, 844],
  [360, 640],
] as const;

describe.each(TAMANOS)('en %i × %i', (width, height) => {
  beforeEach(() => medirDe(width, height));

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
      expect(horasQueSeCortan()).toEqual([]);
    },
  );
});

it.each([
  ['15b no existe', `/cuenta/${idDeCliente(99)}`, 'Ver mis fiados'],
  ['14b vacía', '/fiados', 'Agregar cliente'],
])('%s: la barra queda abajo y no tapa el botón', async (_, ruta, boton) => {
  await abrirEn(servidor, ruta, []);
  await avanzar(300);
  // Lo que comparte padre con la barra tiene que llenar el alto: si no, la barra sube con él.
  let encima = screen.getByRole('button', { name: boton });
  const tieneLaBarra = (e: typeof encima): boolean =>
    e.props.accessibilityLabel === 'Escanear' ||
    e.children.some((h) => typeof h !== 'string' && tieneLaBarra(h));
  while (encima.parent && !tieneLaBarra(encima.parent)) encima = encima.parent;
  const { flex, flexGrow } = (StyleSheet.flatten(encima.props.style as never) ?? {}) as Record<
    string,
    number
  >;
  expect(encima.type === 'RCTScrollView' || (flex ?? flexGrow ?? 0) > 0).toBe(true);
});
