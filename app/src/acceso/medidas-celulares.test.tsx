// CA-27 y los límites de siempre (spec 013; plan.md, «Pantallas»): en «Celulares con tu cuenta», en «Ya
// no entran más celulares», en «Ajustes» y en «Ingreso» con el cierre, estado por estado, dibujado o
// no. A 360 × 640, a 360 × 800, a 390 × 844 y con la letra grande: se llega a todo, ningún aviso ni
// botón queda tapado y nada fijo flota a media pantalla.
import type { TestInstance } from 'test-renderer';

import { cumpleLosLimites, tapados } from '../clientes/tests/pantallas-pagos';
import { cerrarApp } from '../productos/tests/catalogo';
import { contrasteBajo } from '../productos/tests/pantallas';
import { nombreLeido } from '../productos/tests/stock';
import { desdeAbajo, seEscondeBajoLaBarra, vaEnLoQueSeDesplaza } from '../ventas/tests/alturas';
import { toqueSeco } from '../ventas/tests/anular';
import { boton, pulsar, seLee } from '../ventas/tests/pantallas';
import { irA } from '../ventas/tests/ventas';
import {
  aLaVista,
  avanzar,
  conEspacioComun,
  error,
  letrasChicas,
  MENSAJE,
  prepararCelular,
  tocable,
  tocablesChicos,
} from './tests/apoyo';
import {
  EL_23,
  ESTE,
  INFINIX,
  LLENA,
  MOTO,
  OPPO,
  REDMI,
  SAMSUNG,
  SIN_NOMBRE,
  TRES,
} from './tests/celulares';
import {
  alTope,
  avisosTapados,
  cerrarA,
  dejarDeMedir,
  enCelulares,
  flotan,
  medir,
  opcionDe,
  preguntando,
  TEXTO_013 as T,
} from './tests/pantallas-celulares';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('./tests/apoyo')>('./tests/apoyo').almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('./tests/apoyo')>('./tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  jest.useFakeTimers();
  irA(EL_23);
  servidor = prepararCelular();
});
afterEach(async () => {
  dejarDeMedir();
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const R = 'Redmi 23053RN02A';
const LARGO = 'Motorola moto g54 edición muy larga 2026';
/** Todos con el nombre más largo que guarda el servidor y con la fecha más larga. */
const LARGOS = LLENA.map((c) => ({ ...c, modelo: LARGO, usado: SIN_NOMBRE.usado }));
const elTexto = (texto: string): TestInstance =>
  aLaVista().find((e) => e.type === 'Text' && conEspacioComun(nombreLeido(e)) === texto)!;

/** Deja la pantalla en ese estado y devuelve lo que queda pegado abajo, de abajo arriba. */
type Estado = [string, () => Promise<TestInstance[]>];

const cerrarEl = async (celulares: typeof LLENA, nombre: string) => {
  await enCelulares(servidor, celulares);
  await preguntando(nombre);
};
const LISTA: Estado[] = [
  [
    'tres abiertos',
    async () => {
      await enCelulares(servidor);
      await seLee(T.abiertos(3));
      return [];
    },
  ],
  [
    'llena, con uno sin nombre',
    async () => {
      await enCelulares(servidor, LLENA);
      await seLee(T.cierraUno);
      return [];
    },
  ],
  [
    'llena, con nombres largos',
    async () => {
      await enCelulares(servidor, LARGOS);
      await seLee(T.cierraUno);
      return [];
    },
  ],
  [
    'solo este',
    async () => {
      await enCelulares(servidor, [ESTE]);
      await seLee(T.abiertos(1));
      return [];
    },
  ],
  [
    'tope de 1',
    async () => {
      servidor.tope = 1;
      await enCelulares(servidor, [ESTE]);
      await seLee(T.unoALaVez);
      return [];
    },
  ],
  [
    'la pregunta',
    async () => {
      await cerrarEl(TRES, R);
      await seLee(T.siLeFaltan);
      return [await boton(T.no)];
    },
  ],
  [
    'la pregunta con un nombre largo',
    async () => {
      await cerrarEl([ESTE, { ...REDMI, modelo: LARGO }], LARGO);
      return [await boton(T.no)];
    },
  ],
  [
    'la pregunta con su error',
    async () => {
      await cerrarEl(LLENA, R);
      servidor.responder('cerrar_celular', 'sin_conexion');
      await pulsar(T.si);
      await seLee(T.sinRespuesta);
      return [await boton(T.no)];
    },
  ],
  [
    'cerrando',
    async () => {
      await cerrarEl(LLENA, R);
      servidor.responder('cerrar_celular', 'colgado');
      await pulsar(T.si);
      await seLee(T.cerrando);
      return [];
    },
  ],
  [
    'recién cerrado',
    async () => {
      await cerrarEl(LLENA, R);
      await pulsar(T.si);
      await seLee(T.quedo(R), T.loPerdiste);
      return [];
    },
  ],
  [
    'el que ya no estaba (404)',
    async () => {
      await cerrarEl(LLENA, 'Celular sin nombre');
      servidor.responder(
        'cerrar_celular',
        error(404, 'celular_no_existe', MENSAJE.celularNoExiste),
      );
      await pulsar(T.si);
      await seLee(MENSAJE.celularNoExiste);
      return [];
    },
  ],
  [
    'llena y sin internet',
    async () => {
      await enCelulares(servidor, LLENA);
      servidor.cortado = true;
      await avanzar(31_000);
      await seLee(T.paraCerrar);
      return [];
    },
  ],
  [
    'recién cerrado y sin internet',
    async () => {
      await cerrarEl(LLENA, R);
      await pulsar(T.si);
      servidor.cortado = true;
      await avanzar(31_000);
      await seLee(T.paraCerrar);
      return [];
    },
  ],
  [
    'sin internet y sin lista',
    async () => {
      servidor.cortado = true;
      await enCelulares(servidor);
      await seLee(T.paraVer);
      return [];
    },
  ],
  [
    'cargando',
    async () => {
      servidor.responder('ver_celulares', 'colgado');
      await enCelulares(servidor);
      await seLee(T.titulo);
      return [];
    },
  ],
  [
    'no llegó: «Probar de nuevo»',
    async () => {
      servidor.responder('ver_celulares', 'sin_conexion');
      await enCelulares(servidor);
      await seLee(MENSAJE.sinConexion);
      await boton('Probar de nuevo');
      return [];
    },
  ],
];

const elegirEl = async (nombre: string) => {
  await toqueSeco(await opcionDe(nombre));
  await avanzar(300);
};
const elAviso = () =>
  aLaVista().find((e) => e.props.accessibilityRole === 'alert' || e.props.role === 'alert')!;
/** Con uno elegido, otro ocupó el lugar: sale la lista de ahora con su aviso. */
const conOtraLista = async () => {
  await alTope(servidor);
  await elegirEl(R);
  servidor.celulares = [INFINIX, SAMSUNG, MOTO, OPPO, SIN_NOMBRE];
  await pulsar(T.cerrarYEntrar);
  await seLee(T.entroOtro);
  return [await boton(T.eligeUno), elAviso()];
};
const TOPE: Estado[] = [
  [
    'nada elegido',
    async () => {
      await alTope(servidor);
      return [await boton(T.eligeUno)];
    },
  ],
  [
    'nombres largos',
    async () => {
      await alTope(servidor, LARGOS.map((c) => ({ ...c, este: false })));
      return [await boton(T.eligeUno)];
    },
  ],
  [
    'uno elegido',
    async () => {
      await alTope(servidor);
      await elegirEl(R);
      return [await boton(T.cerrarYEntrar)];
    },
  ],
  ['llegó otra lista', conOtraLista],
  [
    'sin respuesta',
    async () => {
      await alTope(servidor);
      await elegirEl('Celular sin nombre');
      servidor.responder('ingresar', 'sin_conexion');
      await pulsar(T.cerrarYEntrar);
      await seLee(MENSAJE.sinConexion);
      return [await boton(T.cerrarYEntrar), elAviso()];
    },
  ],
  [
    'lista vacía',
    async () => {
      servidor.entraUnVendedor = true;
      await alTope(servidor);
      await seLee(T.pideleAlDueno);
      return [];
    },
  ],
];

const AJUSTES: Estado[] = [
  [
    'con la fila nueva',
    async () => {
      await enCelulares(servidor, TRES, '/ajustes');
      await seLee(T.mira);
      return [];
    },
  ],
  [
    'sin internet',
    async () => {
      servidor.cortado = true;
      await enCelulares(servidor, TRES, '/ajustes');
      await seLee(T.necesita);
      return [];
    },
  ],
];

const GRANDE = 1.3;
const TAMANOS = [
  [360, 640, 1],
  [360, 640, GRANDE],
  [360, 800, 1],
  [360, 800, GRANDE],
  [390, 844, 1],
] as const;

describe.each(TAMANOS)('CA-27 · en %i × %i, letra × %d', (width, height, letra) => {
  beforeEach(() => medir(width, height, letra));

  describe.each([
    ['«Celulares con tu cuenta»', LISTA],
    ['«Ya no entran más celulares»', TOPE],
    ['«Ajustes»', AJUSTES],
  ])('%s', (_, estados) => {
    it.each(estados)('%s: los límites de siempre, nada tapado y nada flotando', async (__, poner) => {
      const pegados = await poner();
      await avanzar(300);
      cumpleLosLimites();
      expect(avisosTapados()).toEqual([]);
      expect(tapados(...(pegados.length ? pegados : [await tocable('Volver')]))).toEqual([]);
      expect(flotan(...pegados)).toEqual([]);
    });
  });

  it('«Ingreso», porque entraron desde otro celular: se llega a todo y el aviso no queda tapado', async () => {
    await enCelulares(servidor, TRES, '/inicio');
    servidor.cerrarEste(MENSAJE.otroCelular);
    await avanzar(31_000);
    await seLee(MENSAJE.otroCelular);
    expect(tocablesChicos()).toEqual([]);
    expect(letrasChicas()).toEqual([]);
    // La casilla del PIN no pinta lo que se escribe: lo muestran sus puntos.
    expect(contrasteBajo().filter((bajo) => !bajo.startsWith('casilla'))).toEqual([]);
    expect(tapados()).toEqual([]);
    expect(avisosTapados()).toEqual([]);
  });
});

/** Cuántos puntos le faltan a cada uno para verse entero sin desplazar. */
const escondidos = (...elementos: TestInstance[]) =>
  elementos
    .map((e) => `${conEspacioComun(nombreLeido(e))}: ${seEscondeBajoLaBarra(e)}`)
    .filter((falta) => !falta.endsWith(': 0'));

describe.each([
  [360, 640],
  [360, 800],
  [390, 844],
])('CA-27 · lo que se ve sin desplazar, en %i × %i', (width, height) => {
  beforeEach(() => medir(width, height));

  it('la lista llena cabe entera, con el botón de la última fila', async () => {
    await enCelulares(servidor, LLENA);
    await seLee(T.abiertos(5));
    expect(
      escondidos(await boton(cerrarA('Celular sin nombre')), elTexto('Entró el 8 de noviembre')),
    ).toEqual([]);
  });

  it('al ingresar, los cinco caben encima del botón', async () => {
    await alTope(servidor);
    expect(escondidos(elTexto(T.noEntran), elTexto('Entró el 8 de noviembre'))).toEqual([]);
    expect(escondidos(await opcionDe('Celular sin nombre'))).toEqual([]);
    // El botón no se desplaza: está siempre.
    expect(vaEnLoQueSeDesplaza(await boton(T.eligeUno))).toBe(false);
  });

  it('recién cerrado, el visto y «Cambiar mi PIN»', async () => {
    await enCelulares(servidor, LLENA);
    await preguntando(R);
    await pulsar(T.si);
    await seLee(T.quedo(R));
    expect(
      escondidos(elTexto(T.quedo(R)), elTexto(T.loPerdiste), await boton('Cambiar mi PIN')),
    ).toEqual([]);
  });

  it('la pregunta: lo que va a pasar y los dos botones', async () => {
    await enCelulares(servidor, LLENA);
    await preguntando(R);
    const mirar = [
      elTexto(T.pregunta(R)), elTexto(T.siLeFaltan), await boton(T.si), await boton(T.no),
    ];
    expect(escondidos(...mirar)).toEqual([]);
    expect(tapados(...mirar)).toEqual([]);
  });
});

it('CA-27 · en 360 × 800, con otra lista y su aviso, los cinco también caben', async () => {
  medir(360, 800);
  await conOtraLista();
  expect(escondidos(await opcionDe('Celular sin nombre'))).toEqual([]);
});

it('lo que pide el dibujo: «Cerrar» mide 48 y los dos botones de la pregunta, 56', async () => {
  medir(360, 640);
  await enCelulares(servidor, LLENA);
  const alto = (e: TestInstance) => {
    const { desde, hasta } = desdeAbajo(e);
    return hasta - desde;
  };
  expect(alto(await boton(cerrarA(R)))).toBeGreaterThanOrEqual(48);
  await preguntando(R);
  expect(alto(await boton(T.si))).toBeGreaterThanOrEqual(56);
  expect(alto(await boton(T.no))).toBeGreaterThanOrEqual(56);
});
