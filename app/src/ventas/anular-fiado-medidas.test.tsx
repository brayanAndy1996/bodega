// Los límites de siempre en lo que la 011 cambia al vender y al anular (RNF-09): tocables de 48, letra
// de 14, contraste 4.5, montos y horas enteros, y nada tapado por el pie ni la barra, en 390 × 844 y
// en 360 × 640 (docs/diseno 07d, 07e, 08g, 14c y 26d). «Venta lista» con tiquetera, en
// `tiquetera/fiado.test.tsx`.
import { screen } from 'expo-router/testing-library';

import { avanzar, error, MENSAJE, prepararCelular } from '../acceso/tests/apoyo';
import { ANGEL, CARMEN, CLIENTES, JULIO, LUCIA, unCliente } from '../clientes/tests/clientes';
import { fiadoTrabado } from '../clientes/tests/pagos';
import {
  abrirEn,
  escondidos,
  fiandoCo01,
  fiar,
  medidasDeSiempre,
  medirDe,
  persona,
  TEXTO_010,
} from '../clientes/tests/pantallas';
import { cumpleLosLimites, elTexto, tapados } from '../clientes/tests/pantallas-pagos';
import { cerrarApp } from '../productos/tests/catalogo';
import { yaVendida } from './tests/hechas';
import { arrancar, boton, cerrar, elegir, HOY, pulsar, seLee } from './tests/pantallas';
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

beforeEach(() => {
  servidor.productos = TIENDA_POR_KILO;
});

const LARGA = unCliente(3, { nombre: 'Señora Maximiliana Huamanchumo del 1402B' });
/** CO-01 fiada a alguien que ya pagó S/ 10.00 de ella. */
function yaPagoUnaParte(cliente = LARGA) {
  servidor.clientes = [{ ...cliente, deuda: 0, ultima_vez: null }];
  const id = yaVendida(servidor, 1, 1700, CO_01_COMPLETO, { pago: fiadoA(cliente), hora: HOY });
  servidor.otroCelularPaga(cliente.id, 1000);
  return id;
}
async function preguntando(id = yaPagoUnaParte()) {
  await abrirEn(servidor, `/ventas/${id}`);
  await pulsar('Anular venta');
  await avanzar(700);
  await seLee(TITULO);
}
const TITULO = '¿Anular esta venta?';
const A_FAVOR = [{ ...LUCIA, deuda: -1000, ultima_vez: HOY }, CARMEN, JULIO, ANGEL];
async function fiarSinInternet() {
  await fiandoCo01(servidor);
  await elegir(persona('Sra. Carmen'));
  servidor.cortado = true;
  await pulsar('Fiar S/ 17.00 a Sra. Carmen');
  await avanzar(3500);
  // 012: en «Venta lista», la línea de abajo nombra también a WhatsApp.
  await seLee('Guardada en tu celular', 'WhatsApp y anular necesitan internet');
}

const PANTALLAS: [string, () => Promise<unknown>][] = [
  [
    '26d normal',
    async () => {
      await abrirEn(servidor, `/ventas/${yaPagoUnaParte()}`);
      await boton('Anular venta');
    },
  ],
  ['26d la pregunta, con «Ya te pagó una parte»', () => preguntando()],
  [
    '26d la pregunta, sin respuesta',
    async () => {
      await preguntando();
      servidor.responder('anular_venta', 'sin_conexion');
      await pulsar('Sí, anular');
      await seLee('no se anula dos veces');
    },
  ],
  [
    '26d recién anulada, a favor',
    async () => {
      await preguntando();
      await pulsar('Sí, anular');
      await seLee('Tiene S/ 10.00 a favor');
    },
  ],
  [
    '26d anulada antes',
    async () => {
      const id = yaPagoUnaParte();
      servidor.otroCelularAnula(id);
      await abrirEn(servidor, `/ventas/${id}`);
      await seLee('de su deuda');
    },
  ],
  [
    '26d ya la anuló otro',
    async () => {
      const id = yaPagoUnaParte();
      await preguntando(id);
      servidor.otroCelularAnula(id);
      await pulsar('Sí, anular');
      await seLee('Era un fiado');
    },
  ],
  [
    '26d en la cola',
    async () => {
      await abrirEn(servidor, '/inicio', CLIENTES);
      const id = await fiadoTrabado(servidor, () => fiar(CARMEN, ...CO_01_COMPLETO));
      await cerrar();
      await arrancar(HOY, `/ventas/${id}`);
      await avanzar(4000);
      await seLee('Este fiado todavía no llegó');
    },
  ],
  [
    '26d no aceptada',
    async () => {
      await abrirEn(servidor, '/inicio', CLIENTES);
      servidor.responder('vender', error(404, 'cliente_no_existe', MENSAJE.clienteNoExiste));
      const id = await fiar(CARMEN, ...CO_01_COMPLETO);
      await cerrar();
      await arrancar(HOY, `/ventas/${id}`);
      await avanzar(1000);
      await seLee('Este fiado no entró');
    },
  ],
  ['08g sin internet', fiarSinInternet],
  [
    '08g a favor',
    async () => {
      await fiandoCo01(servidor, [{ ...LUCIA, deuda: -9_999_999, ultima_vez: HOY }]);
      await elegir(persona('Lucía Peña'));
      await pulsar('Fiar S/ 17.00 a Lucía Peña');
      await seLee('Venta registrada', 'a favor');
    },
  ],
  [
    '07d y 07e a favor',
    async () => {
      await fiandoCo01(servidor, A_FAVOR);
      await elegir(persona('Lucía Peña'));
      await seLee('Con esta deberá S/ 7.00');
      cumpleLosLimites();
      await pulsar(TEXTO_010.buscarOtro);
      await seLee('Tiene a favor');
    },
  ],
  [
    '14c',
    async () => {
      await abrirEn(servidor, '/fiados', A_FAVOR);
      await seLee('Tiene a favor');
    },
  ],
];

describe.each([
  [390, 844],
  [360, 640],
])('en %i × %i', (width, height) => {
  beforeEach(() => medirDe(width, height));

  it.each(PANTALLAS)('%s: los límites de siempre, y nada tapado', async (_, abrir) => {
    await abrir();
    await avanzar(300);
    cumpleLosLimites();
  });
});

describe('en 360 × 640, lo que se ve sin desplazar', () => {
  beforeEach(() => medirDe(360, 640));

  it('la pregunta: cuánto se resta, que no devuelva dinero y los dos botones', async () => {
    await preguntando(yaPagoUnaParte(LUCIA));
    const mirar = [
      await elTexto(TITULO), await elTexto(/No le devuelvas dinero\.$/), await boton('Sí, anular'), await boton('No'),
    ];
    expect(escondidos(...mirar)).toEqual([]);
    expect(tapados(...mirar)).toEqual([]);
  });

  it('08g sin internet: el aviso, los tres datos, «Anular venta» y por qué está apagado', async () => {
    await fiarSinInternet();
    const mirar = [
      ...[/^Le fiaste a/, /^Guardada en tu celular/, '4 productos', 'Ahora debe', 'Hora'].map((texto) =>
        screen.getByText(texto),
      ),
      // 012: los demás botones de la pantalla, y la línea que ahora nombra también a WhatsApp.
      ...(await Promise.all(
        ['Nueva venta', 'Enviar detalle por WhatsApp', 'Volver al inicio', 'Anular venta'].map(boton),
      )),
      await elTexto('WhatsApp y anular necesitan internet'),
    ];
    expect(escondidos(...mirar)).toEqual([]);
    expect(tapados(...mirar)).toEqual([]);
  });

  it('recién anulada: qué se restó, que no devuelva dinero y «Listo»', async () => {
    await preguntando(yaPagoUnaParte(LUCIA));
    await pulsar('Sí, anular');
    await seLee('Venta anulada');
    const mirar = [
      await elTexto('Venta anulada'), await elTexto(/No le devuelvas dinero\.$/), await boton('Listo'),
    ];
    expect(escondidos(...mirar)).toEqual([]);
    expect(tapados(...mirar)).toEqual([]);
  });
});
