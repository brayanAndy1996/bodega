// CA-17 (spec 021): que entre en un celular (plan.md, «Pantallas»; docs/diseno 43, 44, 20d, 02l, 19b y 22c).
// Tocables de 48, letra de 14 o más, contraste y nada tapado, a 360 × 640 y a 390 × 844, también con la letra
// grande. Las alturas se calculan por lo bajo (`ventas/tests/alturas.ts`).
import { fireEvent } from 'expo-router/testing-library';
import { Linking } from 'react-native';

import { cumpleLosLimites, elTexto, tapados } from '../clientes/tests/pantallas-pagos';
import { cerrarApp } from '../productos/tests/catalogo';
import { contrasteBajo } from '../productos/tests/pantallas';
import { seEscondePor } from '../ventas/tests/alturas';
import { arrancar, boton, pulsar, seLee } from '../ventas/tests/pantallas';
import { irA } from '../ventas/tests/ventas';
import {
  avanzar,
  BODEGA,
  campo,
  error,
  guardarSesion,
  letrasChicas,
  llenarRegistro,
  MENSAJE,
  prepararCelular,
  tocablesChicos,
} from './tests/apoyo';
import { EL_23, SAMSUNG, TRES } from './tests/celulares';
import { avisosTapados, dejarDeMedir, medir } from './tests/pantallas-celulares';
import {
  crearElPin,
  enCrear,
  enOlvide,
  entrarCon,
  enYaTiene,
  llenarCrear,
  loSacaron,
  opcionDeCerrar,
  TEXTO_021 as T,
} from './tests/pin-olvidado';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('./tests/apoyo')>('./tests/apoyo').almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('./tests/apoyo')>('./tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
const nombreDeAntes = BODEGA.nombre;
beforeEach(() => {
  jest.useFakeTimers();
  irA(EL_23);
  servidor = prepararCelular();
  jest.spyOn(Linking, 'openURL').mockReset().mockRejectedValue(new Error('No se pudo'));
});
afterEach(async () => {
  BODEGA.nombre = nombreDeAntes;
  dejarDeMedir();
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

/** Un estado, cómo se llega y su botón principal, si a 360 × 640 se tiene que ver sin desplazar. */
type Estado = [nombre: string, poner: () => Promise<unknown>, principal: string | null];

const DE_AFUERA: Estado[] = [
  ['43 con WhatsApp', () => enOlvide(), T.escribir],
  [
    '43 sin contacto',
    async () => {
      servidor.contacto = null;
      await enOlvide();
      await seLee(T.escribele);
    },
    T.tengoCodigo,
  ],
  [
    '43 sin internet',
    async () => {
      servidor.cortado = true;
      await enOlvide();
      await seLee(T.sinInternet);
    },
    T.tengoCodigo,
  ],
  [
    '43 cuando WhatsApp no se abre',
    async () => {
      await enOlvide();
      await pulsar(T.escribir);
      await elTexto(/no pudo abrir WhatsApp/);
    },
    null,
  ],
  ['43 «Mi número ya tiene cuenta»', () => enYaTiene(servidor), T.escribir],
  [
    '43 «Mi número ya tiene cuenta» sin contacto',
    async () => {
      servidor.contacto = null;
      await enYaTiene(servidor);
      await seLee(T.siEsDeOtroSinContacto);
    },
    T.tengoCuenta,
  ],
  [
    '44 sin internet',
    async () => {
      servidor.cortado = true;
      await enCrear();
      await seLee(T.crearSinInternet);
    },
    null,
  ],
  // `tasks.md`, P1: en esta el botón sigue abajo, al desplazar.
  ['44 vacía', () => enCrear(), null],
  [
    '44 con el código errado',
    async () => {
      await enCrear();
      await llenarCrear();
      await pulsar(T.boton);
      await seLee(MENSAJE.codigoErrado);
      await boton(T.pedirOtro);
    },
    null,
  ],
  [
    '44 sin respuesta',
    async () => {
      servidor.responder('crear_pin_con_codigo', 'sin_conexion');
      await enCrear();
      await llenarCrear();
      await pulsar(T.boton);
      await seLee(T.sinRespuesta);
    },
    null,
  ],
  [
    '20d con el mensaje más largo, apagada',
    async () => {
      guardarSesion();
      await loSacaron(servidor, MENSAJE.pinRestablecido);
      await opcionDeCerrar();
    },
    'Ingresar',
  ],
  [
    '20d encendida y con lo escrito',
    async () => {
      guardarSesion();
      await loSacaron(servidor);
      await fireEvent.press(await opcionDeCerrar());
    },
    'Ingresar',
  ],
  [
    '19b con el 409',
    async () => {
      servidor.responder(
        'registrar_bodega',
        error(409, 'celular_registrado', MENSAJE.celularRegistrado),
      );
      await arrancar(EL_23, '/registro');
      await llenarRegistro();
      await pulsar('Crear mi bodega');
      await boton(T.yoNo);
    },
    null,
  ],
  [
    '22c Cambiar mi PIN',
    async () => {
      guardarSesion();
      await arrancar(EL_23, '/cambiar-pin');
      await campo('Tu PIN de ahora');
      await boton(T.olvidaste);
    },
    null,
  ],
];

const EN_INICIO: Estado[] = [
  [
    '02l con el PIN nuevo',
    async () => {
      await crearElPin(servidor);
      await seLee(T.yaVale);
    },
    null,
  ],
  [
    '02l tras cerrar 2 celulares',
    async () => {
      guardarSesion();
      servidor.celulares = [{ ...SAMSUNG, este: true }];
      await loSacaron(servidor);
      servidor.celulares = TRES.slice(1);
      await fireEvent.press(await opcionDeCerrar());
      await entrarCon();
      await seLee(T.cerramos(2));
    },
    T.cambiar,
  ],
];

const TAMANOS = [
  [360, 640, 1],
  [360, 640, 1.3],
  [390, 844, 1],
  [390, 844, 1.3],
] as const;

describe.each(TAMANOS)('CA-17 · en %i × %i, letra × %d', (width, height, letra) => {
  beforeEach(() => medir(width, height, letra));

  it.each(DE_AFUERA)('%s: se llega a todo', async (_, poner) => {
    await poner();
    await avanzar(300);
    expect(tocablesChicos()).toEqual([]);
    expect(letrasChicas()).toEqual([]);
    // Las casillas de los PIN no pintan lo que se escribe: lo muestran sus puntos.
    expect(contrasteBajo().filter((bajo) => !bajo.startsWith('casilla'))).toEqual([]);
    expect(tapados()).toEqual([]);
    expect(avisosTapados()).toEqual([]);
  });

  it.each(EN_INICIO)('%s: se llega a todo', async (_, poner) => {
    // El más largo: 40 letras, en dos renglones.
    BODEGA.nombre = 'Bodega y Librería Santa Rosa de la Unión';
    await poner();
    await avanzar(300);
    cumpleLosLimites();
    expect(avisosTapados()).toEqual([]);
  });
});

describe.each([
  [360, 640],
  [390, 844],
])('CA-17 · en %i × %i, sin desplazar', (width, height) => {
  const conPrincipal = [...DE_AFUERA, ...EN_INICIO].filter(([, , principal]) => principal);

  it.each(conPrincipal)('%s: su botón principal se ve entero', async (_, poner, principal) => {
    medir(width, height);
    await poner();
    expect(seEscondePor(await boton(principal!))).toBe(0);
  });
});

it('CA-17 · en 390 × 844, «Crear mi PIN» se ve entero también con un error', async () => {
  medir(390, 844);
  servidor.responder('crear_pin_con_codigo', 'sin_conexion');
  await enCrear();
  expect(seEscondePor(await boton(T.boton))).toBe(0);
  await llenarCrear();
  await pulsar(T.boton);
  await seLee(T.sinRespuesta);
  expect(seEscondePor(await boton(T.boton))).toBe(0);
});
