// Los límites de siempre en las pantallas de fiar (CA-15 de la 002 y RNF-09): tocables de 48, letra
// de 14, contraste 4.5, todo lo que se toca con nombre, y ningún monto ni hora partidos, en un
// celular de 390 × 844 y en uno de 360 × 640 (spec 010, docs/diseno 07b, 07c, 08f, 02g, 24b y 26c).
import { screen } from 'expo-router/testing-library';

import {
  avanzar,
  error,
  escribir,
  letrasChicas,
  MENSAJE,
  montosQueSeCortan,
  nombresTocables,
  prepararCelular,
  tocablesChicos,
} from '../acceso/tests/apoyo';
import { CARMEN, CLIENTES, unCliente } from '../clientes/tests/clientes';
import {
  abrirEn,
  BUSCAR_CLIENTE,
  escondidos,
  FIADO,
  fiandoCo01,
  fiar,
  horasQueSeCortan,
  medidasDeSiempre,
  medirDe,
  persona,
  sinInternetDesdeAyer,
  TEXTO_010 as T,
} from '../clientes/tests/pantallas';
import { cerrarApp } from '../productos/tests/catalogo';
import { contrasteBajo } from '../productos/tests/pantallas';
import { yaVendida } from './tests/hechas';
import { elegir, HOY, irACobrar, pulsar, seLee, venderDeTodo } from './tests/pantallas';
import { CO_01_COMPLETO, fiadoA, irA, TIENDA_POR_KILO } from './tests/ventas';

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

const PANTALLAS: [string, () => Promise<unknown>][] = [
  [
    '07b con Carmen elegida',
    async () => {
      await fiandoCo01(servidor);
      await elegir(persona('Sra. Carmen'));
      await seLee('Con esta deberá');
    },
  ],
  [
    '07b con un nombre largo que se repite',
    async () => {
      const deuda = 9_999_999;
      await fiandoCo01(servidor, [
        unCliente(1, { nombre: LARGO, deuda, celular: '987654321' }),
        unCliente(2, { nombre: LARGO }),
      ]);
      await elegir(/termina en 321/);
      await seLee('Con esta deberá');
    },
  ],
  ['07b sin clientes', () => fiandoCo01(servidor, [])],
  [
    '07b sin internet',
    async () => {
      await sinInternetDesdeAyer(servidor);
      await venderDeTodo(...CO_01_COMPLETO);
      await irACobrar();
      await elegir(FIADO);
      await elegir(persona('Sra. Carmen'));
      await seLee(T.necesita);
    },
  ],
  [
    '07c buscando',
    async () => {
      await fiandoCo01(servidor);
      await pulsar(T.buscarOtro);
      await escribir(BUSCAR_CLIENTE, 'car');
    },
  ],
  [
    '07c sin resultado',
    async () => {
      await fiandoCo01(servidor);
      await pulsar(T.buscarOtro);
      await escribir(BUSCAR_CLIENTE, 'juana');
      await seLee(T.noEncuentro('juana'));
    },
  ],
  [
    '08f sin internet',
    async () => {
      await fiandoCo01(servidor);
      await elegir(persona('Sra. Carmen'));
      servidor.cortado = true;
      await pulsar('Fiar S/ 17.00 a Sra. Carmen');
      await seLee('Le fiaste a', 'Guardada en tu celular');
    },
  ],
  [
    '02g con la última fiada',
    async () => {
      await fiandoCo01(servidor);
      await elegir(persona('Sra. Carmen'));
      await pulsar('Fiar S/ 17.00 a Sra. Carmen');
      await pulsar('Volver al inicio');
      await seLee('Última venta');
    },
  ],
  [
    '24b con uno por enviar y otro no aceptado',
    async () => {
      await sinInternetDesdeAyer(servidor);
      await fiar(CARMEN, ...CO_01_COMPLETO);
      servidor.responder('vender', error(404, 'cliente_no_existe', MENSAJE.clienteNoExiste));
      servidor.cortado = false;
      await avanzar(31_000);
      servidor.cortado = true;
      await fiar(CARMEN, ...CO_01_COMPLETO);
      await pulsar(/no entró a tus cuentas/);
      await seLee('Fiado a Sra. Carmen');
    },
  ],
  [
    '26c',
    async () => {
      servidor.productos = TIENDA_POR_KILO;
      servidor.clientes = CLIENTES;
      const id = yaVendida(servidor, 1, 1700, CO_01_COMPLETO, { pago: fiadoA(CARMEN), hora: HOY });
      await abrirEn(servidor, `/ventas/${id}`);
      await seLee('Fiaste');
    },
  ],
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

it('plan.md · a 360 × 640, en «Venta lista» sin internet se ven el aviso y los tres datos', async () => {
  medirDe(360, 640);
  await fiandoCo01(servidor);
  await elegir(persona('Sra. Carmen'));
  servidor.cortado = true;
  await pulsar('Fiar S/ 17.00 a Sra. Carmen');
  await seLee('Guardada en tu celular');
  expect(
    escondidos(
      ...[/^Le fiaste a/, /^Guardada en tu celular/, '4 productos', 'Ahora debe', 'Hora'].map(
        (texto) => screen.getByText(texto),
      ),
    ),
  ).toEqual([]);
});
