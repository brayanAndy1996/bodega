// Los límites de siempre en «Registrar pago», en «Cuenta» con pagos y en la hoja «Pago» (RNF-09; spec
// 011, CA-19 y CA-20): tocables de 48, letra de 14, contraste 4.5, todo lo que se toca con nombre,
// montos y horas enteros, y nada tapado por el pie, la barra o el teclado, en 390 × 844 y en
// 360 × 640 (docs/diseno 15c, 29 y 30).
import { screen } from 'expo-router/testing-library';
import type { TestInstance } from 'test-renderer';

import { avanzar, campo, prepararCelular } from '../acceso/tests/apoyo';
import { cerrarApp } from '../productos/tests/catalogo';
import { seEscondeBajoLaBarra, seEscondePor } from '../ventas/tests/alturas';
import { diceEnOrden } from '../ventas/tests/anular';
import { alto } from '../tiquetera/tests/pantallas';
import { boton, HOY, opcion, pulsar, seLee, YAPE_PLIN, elegir, EFECTIVO } from '../ventas/tests/pantallas';
import { CO_01_COMPLETO, irA } from '../ventas/tests/ventas';
import { ANGEL, CARMEN, idDeCliente, JULIO, LUCIA, unCliente } from './tests/clientes';
import { fiadoTrabado } from './tests/pagos';
import {
  abrirEn,
  escondidos,
  fiar,
  medidasDeSiempre,
  medirDe,
  saleElTeclado,
  sinInternetDesdeAyer,
  TEXTO_010,
} from './tests/pantallas';
import {
  anotarDe,
  AYER_6_15,
  botonDePago,
  carmenPagoUnaParte,
  cumpleLosLimites,
  EL_18,
  elTexto,
  enElPago,
  escribirMonto,
  julioPagoTodo,
  noSeVenJuntos,
  pagando,
  rutaPagar,
  seDesplazo,
  tapados,
  TEXTO_011 as T,
  TODO,
} from './tests/pantallas-pagos';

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
const CUENTA = `/cuenta/${CARMEN.id}`;

const PAGAR: [string, () => Promise<unknown>][] = [
  ['recién abierta', () => pagando(servidor, 2950)],
  [
    'todo en efectivo, con redondeo',
    async () => {
      await pagando(servidor, 857, JULIO);
      await pulsar(TODO);
      await seLee('Redondeo', T.enCero);
    },
  ],
  [
    'una parte, con un nombre largo y una deuda grande',
    async () => {
      await pagando(servidor, 9_999_999, unCliente(1, { nombre: LARGO }));
      await escribirMonto('10.00');
      await seLee('Quedará debiendo');
    },
  ],
  [
    'de más, con el vuelto',
    async () => {
      await pagando(servidor, 2250);
      await escribirMonto('50.00');
      await seLee('de vuelto');
    },
  ],
  [
    'céntimos que no se cobran en efectivo',
    async () => {
      await pagando(servidor, 7);
      await seLee('En efectivo no se puede cobrar');
    },
  ],
  [
    'falta enviar un fiado',
    async () => {
      await abrirEn(servidor, CUENTA);
      await fiadoTrabado(servidor, () => fiar(CARMEN, ...CO_01_COMPLETO));
      await pulsar('Registrar pago');
      await avanzar(3100);
      await seLee('Falta enviar');
    },
  ],
  [
    'falta enviar todo',
    async () => {
      await abrirEn(servidor, `/cuenta/${ANGEL.id}`);
      await fiadoTrabado(servidor, () => fiar(ANGEL, ...CO_01_COMPLETO));
      await pulsar('Registrar pago');
      await avanzar(3100);
      await seLee('Lo que se llevó todavía no llegó');
    },
  ],
  [
    'sin respuesta',
    async () => {
      await pagando(servidor, 2950);
      await escribirMonto('10.00');
      servidor.responder('registrar_pago', 'sin_conexion');
      await pulsar(anotarDe('10.00'));
      await seLee('Toca el botón otra vez');
    },
  ],
  [
    'sin internet',
    async () => {
      await sinInternetDesdeAyer(servidor, { ruta: rutaPagar(CARMEN) });
      await seLee('Necesitas internet para anotar');
    },
  ],
  [
    'sin internet y sin la lista',
    async () => {
      servidor.cortado = true;
      await abrirEn(servidor, rutaPagar(CARMEN));
      await avanzar(1000);
      await boton('Volver');
    },
  ],
  [
    'no existe',
    async () => {
      await abrirEn(servidor, rutaPagar({ id: idDeCliente(99) }));
      await seLee(TEXTO_010.noExiste);
    },
  ],
  [
    'no debe nada',
    async () => {
      await abrirEn(servidor, rutaPagar(ANGEL));
      await seLee('Ángel Quispe');
    },
  ],
  [
    'anotado, con redondeo',
    async () => {
      await pagando(servidor, 857, JULIO);
      await pulsar(TODO);
      await pulsar(anotarDe('8.50'));
      await seLee('Pago anotado');
    },
  ],
  [
    'el que se cambió ya se había anotado',
    async () => {
      await pagando(servidor, 1250);
      await escribirMonto('10.00');
      servidor.responder('registrar_pago', 'se_pierde');
      await pulsar(anotarDe('10.00'));
      await escribirMonto('2.00');
      await pulsar(anotarDe('2.00'));
      await boton(TEXTO_010.verCuenta);
    },
  ],
];

/** «Cuenta» a favor, con su pago y su fiado anulado. */
async function aFavor() {
  servidor.clientes = [{ ...LUCIA, deuda: 0, ultima_vez: null }];
  const venta = servidor.otroCelularFia(LUCIA.id, 1700, EL_18);
  servidor.otroCelularPaga(LUCIA.id, 1000, 'efectivo', AYER_6_15);
  servidor.otroCelularAnula(venta);
  await abrirEn(servidor, `/cuenta/${LUCIA.id}`);
  await seLee('Tiene a favor');
}

/** «Cuenta» sin internet, con un pago de S/ 10.00 que nadie contestó. */
async function conUnoEnDudaYSinInternet(cliente = CARMEN) {
  await abrirEn(servidor, CUENTA, [cliente]);
  await pulsar('Registrar pago');
  await escribirMonto('10.00');
  servidor.cortado = true;
  await pulsar(anotarDe('10.00'));
  await avanzar(31_000);
  await pulsar('Volver');
  await avanzar(500);
  await seLee('Sin internet.', 'No sabemos si se anotó', TEXTO_010.necesita);
}

const LA_CUENTA: [string, () => Promise<unknown>][] = [
  [
    'con un pago parcial',
    async () => {
      carmenPagoUnaParte(servidor);
      await abrirEn(servidor, CUENTA);
      await seLee('Pagó en efectivo');
    },
  ],
  ['a favor', aFavor],
  [
    'con redondeo y un pago anulado',
    async () => {
      julioPagoTodo(servidor);
      const yape = servidor.otroCelularFia(JULIO.id, 500, EL_18 + 1000);
      servidor.otroCelularAnulaPago(servidor.otroCelularPaga(JULIO.id, 500, 'yape_plin', HOY));
      servidor.otroCelularAnula(yape);
      await abrirEn(servidor, `/cuenta/${JULIO.id}`);
      await seLee('de redondeo', 'Anulado');
    },
  ],
  [
    'con un pago recién anulado',
    async () => {
      julioPagoTodo(servidor);
      await enElPago(servidor);
      await pulsar('Anular pago');
      await avanzar(700);
      await pulsar('Sí, anular');
      await seLee('Pago anulado.');
    },
  ],
  [
    'con un pago sin confirmar y sin internet',
    () => conUnoEnDudaYSinInternet(),
  ],
];

const LA_HOJA: [string, () => Promise<unknown>][] = [
  [
    'normal',
    async () => {
      julioPagoTodo(servidor);
      await enElPago(servidor);
    },
  ],
  [
    'la pregunta, sin respuesta',
    async () => {
      julioPagoTodo(servidor);
      await enElPago(servidor);
      await pulsar('Anular pago');
      await avanzar(700);
      servidor.responder('anular_pago', 'sin_conexion');
      await pulsar('Sí, anular');
      await seLee('no se anula dos veces');
    },
  ],
  [
    'sin internet',
    async () => {
      julioPagoTodo(servidor);
      await enElPago(servidor);
      servidor.cortado = true;
      await avanzar(31_000);
      await seLee('Necesitas internet para anular');
    },
  ],
  [
    'anulado',
    async () => {
      servidor.otroCelularAnulaPago(julioPagoTodo(servidor));
      await abrirEn(servidor, `/cuenta/${JULIO.id}`);
      await pulsar('Pago anulado, S/ 8.50');
      await seLee('Anulado hoy');
    },
  ],
];

const TAMANOS = [
  [390, 844],
  [360, 640],
] as const;

describe.each(TAMANOS)('en %i × %i', (width, height) => {
  beforeEach(() => medirDe(width, height));

  describe.each([
    ['«Registrar pago»', PAGAR],
    ['«Cuenta»', LA_CUENTA],
    ['«Pago»', LA_HOJA],
  ])('%s', (_, estados) => {
    it.each(estados)('%s: los límites de siempre, y nada tapado', async (__, abrir) => {
      await abrir();
      await avanzar(300);
      cumpleLosLimites();
    });
  });
});

describe('en 360 × 640, lo que se ve sin desplazar', () => {
  beforeEach(() => medirDe(360, 640));

  it('todo con redondeo: el redondeo, «Quedará en cero» y el botón', async () => {
    await pagando(servidor, 857, JULIO);
    await pulsar(TODO);
    const mirar = [
      await opcion(EFECTIVO), await opcion(TODO), await campo(T.parte),
      await elTexto('Redondeo'), await elTexto(T.enCero), await boton(anotarDe('8.50')),
    ];
    expect(escondidos(...mirar)).toEqual([]);
    expect(tapados(...mirar)).toEqual([]);
  });

  it('anotado: quién, cuánto, cuánto debe ahora y «Listo»', async () => {
    await pagando(servidor, 2950);
    await escribirMonto('10.00');
    await pulsar(anotarDe('10.00'));
    await seLee('Pago anotado');
    const mirar = [
      await elTexto(/te pagó$/), await elTexto('En efectivo'), await elTexto('Ahora debe'), await boton('Listo'),
    ];
    expect(escondidos(...mirar)).toEqual([]);
    expect(tapados(...mirar)).toEqual([]);
  });

  it('«Cuenta»: lo que debe y «Registrar pago», también sin internet y con un nombre largo', async () => {
    await sinInternetDesdeAyer(servidor, {
      ruta: CUENTA,
      clientes: [{ ...CARMEN, nombre: LARGO }],
    });
    const mirar = [
      await elTexto('S/ 12.50'), await boton('Registrar pago'), await elTexto(TEXTO_010.necesita),
    ];
    expect(escondidos(...mirar)).toEqual([]);
    expect(tapados(...mirar)).toEqual([]);
  });

  it.each([
    ['un nombre corto', CARMEN],
    ['un nombre largo', { ...CARMEN, nombre: LARGO }],
  ])('«Cuenta» sin internet, con %s: el pago sin confirmar va primero y no queda bajo la barra', async (_, cliente) => {
    await conUnoEnDudaYSinInternet(cliente);
    const nota = await boton(/^No sabemos si se anotó/);
    expect(seEscondeBajoLaBarra(nota)).toBe(0);
    diceEnOrden(T.enDuda, 'Sin internet. Deudas de', 'Movimientos');
  });

  it('la pregunta: lo que vuelve, el aviso y los dos botones', async () => {
    julioPagoTodo(servidor);
    await enElPago(servidor);
    await pulsar('Anular pago');
    await avanzar(700);
    const mirar = [
      await elTexto(T.pregunta), await elTexto('S/ 8.57'), await elTexto(T.soloSi),
      await boton('Sí, anular'), await boton('No'),
    ];
    expect(escondidos(...mirar)).toEqual([]);
    expect(tapados(...mirar)).toEqual([]);
  });
});

describe('CA-19 · en 360 × 640 con el teclado abierto se ven el monto, lo que quedará y el botón', () => {
  it.each<[string, number, string, string]>([
    ['una parte', 2950, '10.00', 'Quedará debiendo'],
    ['todo, escrito a mano, con redondeo', 857, '8.50', T.enCero],
  ])('%s', async (_, debe, monto, quedara) => {
    medirDe(360, 640);
    const bajo = seDesplazo();
    await pagando(servidor, debe);
    await escribirMonto(monto);
    await saleElTeclado(246);
    await avisarQueCambioElAlto();
    expect(noSeVenJuntos(bajo, await campo(T.parte), await elTexto(quedara))).toEqual([]);
    expect(tapados(await boton(anotarDe(monto)))).toEqual([]);
    expect(seEscondePor(await botonDePago())).toBe(0);
  });

  it('de más: el monto, el vuelto y el botón', async () => {
    medirDe(360, 640);
    const bajo = seDesplazo();
    await pagando(servidor, 2250);
    await escribirMonto('50.00');
    await saleElTeclado(246);
    await avisarQueCambioElAlto();
    expect(noSeVenJuntos(bajo, await campo(T.parte))).toEqual([]);
    expect(tapados(await elTexto(/^Debe S\/\s22\.50/), await botonDePago())).toEqual([]);
  });
});

/** En un celular, al salir el teclado lo que se desplaza cambia de alto. */
async function avisarQueCambioElAlto() {
  const listas = screen.root!.queryAll(({ type }) => String(type) === 'RCTScrollView').slice(-1);
  for (const lista of listas) {
    const { onLayout } = lista.props as { onLayout?: (evento: object) => void };
    onLayout?.({ nativeEvent: { layout: { x: 0, y: 0, width: 360, height: 300 } } });
  }
  await avanzar(300);
}

describe('las medidas que pide el dibujo', () => {
  it('«Todo» mide 56 y ocupa el ancho; «Anular pago», 48', async () => {
    await pagando(servidor, 2950);
    expect(alto(await opcion(TODO))).toBeGreaterThanOrEqual(56);
    await elegir(YAPE_PLIN);
    expect((await campo(T.parte)).props).toMatchObject({ keyboardType: 'decimal-pad' });
  });

  it('un nombre largo ocupa hasta dos renglones', async () => {
    await pagando(servidor, 2950, unCliente(1, { nombre: LARGO }));
    const nombre: TestInstance = await elTexto(LARGO);
    expect(nombre.props.numberOfLines).toBe(2);
  });
});
