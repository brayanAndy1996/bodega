// CA-15 (spec 023) · que entre en un celular: las pantallas nuevas y las que cambian, estado por estado, a 360 ×
// 640, 360 × 800 y 390 × 844, y con la letra grande (plan.md, «Pantallas»; docs/diseno 01d, 10i, 11i, 12e, 16d,
// 18h, 32c y 48 a 51). Tocables de 48, letra de 14 o más, contraste y nada tapado. Las alturas se calculan por
// lo bajo (`ventas/tests/alturas.ts`).
import { Linking } from 'react-native';

import {
  avanzar,
  BODEGA,
  escribir,
  letrasChicas,
  MENSAJE,
  prepararCelular,
  tocablesChicos,
} from '../acceso/tests/apoyo';
import { ESTE, LLENA } from '../acceso/tests/celulares';
import { avisosTapados, dejarDeMedir, medir } from '../acceso/tests/pantallas-celulares';
import { TEXTO_021 } from '../acceso/tests/pin-olvidado';
import { VENCIDA } from '../acceso/tests/plan';
import { elMartes } from '../acceso/tests/resumen';
import { EL_28, idDeVendedor, LOS_VENDEDORES, MARIA, MAXIMILIANO, ROSA } from '../acceso/tests/vendedores';
import { CARMEN, JULIO } from '../clientes/tests/clientes';
import { cumpleLosLimites, tapados } from '../clientes/tests/pantallas-pagos';
import { T as PLAN } from '../plan/tests/apoyo';
import { cerrarApp } from '../productos/tests/catalogo';
import { contrasteBajo } from '../productos/tests/pantallas';
import { seEscondeBajoLaBarra } from '../ventas/tests/alturas';
import { arrancar, boton, pulsar, seLee } from '../ventas/tests/pantallas';
import { irA, LECHE, TIENDA_POR_KILO } from '../ventas/tests/ventas';
import {
  abrirComoDueno,
  abrirComoVendedor,
  agregando,
  CODIGO,
  conElCodigo,
  enPersona,
  filaDe,
  llenarVendedor,
  PIN,
  preguntando,
  type Servidor,
  T,
} from './tests/apoyo';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: Servidor;
beforeEach(() => {
  jest.useFakeTimers();
  irA(EL_28);
  servidor = prepararCelular();
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});
beforeEach(() => {
  servidor.vendedores = LOS_VENDEDORES;
  servidor.productos = TIENDA_POR_KILO;
  servidor.clientes = [CARMEN, JULIO];
  servidor.resumen = elMartes();
  jest.spyOn(Linking, 'openURL').mockReset().mockRejectedValue(new Error('No se pudo'));
});
const nombreDeAntes = BODEGA.nombre;
afterEach(() => {
  BODEGA.nombre = nombreDeAntes;
  dejarDeMedir();
});

/** 40 letras, lo más que se guarda. */
const LARGO = 'Maximiliano Alejandro Fernández del Cast';
const LARGA = { ...MARIA, nombre: LARGO };

/** Un estado, cómo se llega y los botones que a 360 × 640 se ven sin desplazar. */
type Estado = [nombre: string, poner: () => Promise<unknown>, seVen: (string | RegExp)[]];

const DEL_DUENO: Estado[] = [
  ['48 con tres', () => abrirComoDueno(servidor), [filaDe('María'), filaDe('Maximiliano'), T.agregar]],
  [
    '48 con diez, de nombre largo',
    () =>
      abrirComoDueno(servidor, {
        vendedores: Array.from({ length: 10 }, (_, i) => ({ ...LARGA, id: idDeVendedor(i + 20) })),
      }),
    [T.agregar],
  ],
  ['48 ninguno', () => abrirComoDueno(servidor, { vendedores: [] }), [T.agregar]],
  ['48 nadie con acceso', () => abrirComoDueno(servidor, { vendedores: [ROSA] }), [filaDe('Rosa'), T.agregar]],
  [
    '48 en Básico',
    () => {
      servidor.topeDeVendedores = 0;
      return abrirComoDueno(servidor, { vendedores: [{ ...MARIA, estado: 'sin_acceso_por_plan' }] });
    },
    [filaDe('María')],
  ],
  [
    '48 en «Solo ver»',
    async () => {
      servidor.vence(VENCIDA);
      await abrirComoDueno(servidor);
      await seLee(T.noSeAnota);
    },
    [T.agregar],
  ],
  [
    '48 sin internet',
    async () => {
      servidor.cortado = true;
      await abrirComoDueno(servidor);
      await seLee(T.paraVer);
    },
    [T.probar],
  ],
  [
    '48 recién quitada',
    async () => {
      await preguntando(servidor);
      await pulsar(T.si);
      await seLee(T.yaNoEntra('María'));
    },
    [T.cambiar, T.agregar],
  ],
  ['49 vacía', () => agregando(servidor), [T.crearCodigo]],
  [
    '49 con el mensaje más largo',
    async () => {
      servidor.conOtraCuenta.add('900000002');
      await agregando(servidor);
      await llenarVendedor();
      await pulsar(T.crearCodigo);
      await seLee(MENSAJE.numeroDeOtraCuenta);
    },
    [],
  ],
  [
    '49 sin respuesta',
    async () => {
      servidor.responder('agregar_vendedor', 'sin_conexion');
      await agregando(servidor);
      await llenarVendedor();
      await pulsar(T.crearCodigo);
      await seLee(T.noSabemos);
    },
    [],
  ],
  ['50 recién creado', () => conElCodigo(servidor), [T.enviar, T.listo]],
  [
    '50 con «Mientras no lo use…», lo más alto que se dibujó',
    async () => {
      await enPersona(servidor);
      await escribir(T.escribeTuPin, PIN);
      await pulsar(T.crearOtro);
      await seLee(T.mientras);
    },
    [T.enviar, T.listo],
  ],
  [
    '50 de alguien con nombre largo, y WhatsApp no se abre',
    async () => {
      await enPersona(servidor, LARGA, [LARGA]);
      await escribir(T.escribeTuPin, PIN);
      await pulsar(T.crearOtro);
      await pulsar(T.enviar);
      await seLee(T.noSeAbrio, T.codigo);
    },
    [],
  ],
  ['51 con acceso', () => enPersona(servidor), [T.crearOtro, T.quitar]],
  ['51 por entrar', () => enPersona(servidor, MAXIMILIANO), [T.crearOtro, T.quitar]],
  ['51 sin acceso', () => enPersona(servidor, ROSA), [T.volverADar]],
  [
    '51 sin respuesta al crear el código',
    async () => {
      servidor.responder('dar_codigo_a_vendedor', 'sin_conexion');
      await enPersona(servidor);
      await escribir(T.escribeTuPin, PIN);
      await pulsar(T.crearOtro);
      await seLee(T.noSabemosDelCodigo);
    },
    [],
  ],
  [
    '51 un enlace a quien no está',
    async () => {
      await abrirComoDueno(servidor, { ruta: `/vendedores/${MARIA.id}`, vendedores: [ROSA] });
      await seLee(T.noEsta);
    },
    ['Volver'],
  ],
  ['51 la pregunta', () => preguntando(servidor), [T.si, T.no]],
  [
    '51 la pregunta, sin respuesta',
    async () => {
      await preguntando(servidor);
      servidor.responder('quitar_vendedor', 'sin_conexion');
      await pulsar(T.si);
      await seLee(T.sinRespuestaAlQuitar);
    },
    [T.si, T.no],
  ],
  [
    '18h Ajustes',
    async () => {
      await abrirComoDueno(servidor, { ruta: '/ajustes' });
      await seLee(T.conAcceso(2));
    },
    [],
  ],
  [
    '32c Celulares con nombres, llena',
    async () => {
      servidor.celulares = LLENA.map((c) => (c === ESTE ? c : { ...c, persona: LARGO }));
      await abrirComoDueno(servidor, { ruta: '/celulares' });
      await seLee(LARGO);
    },
    [],
  ],
  ['«Mi plan»', () => abrirComoDueno(servidor, { ruta: '/mi-plan' }), []],
];

const DEL_VENDEDOR: Estado[] = [
  ['10i Detalle', () => abrirComoVendedor(servidor, `/producto/${LECHE.id}`), ['Llegó más', 'Corregir']],
  ['11i Producto nuevo', () => abrirComoVendedor(servidor, '/producto/nuevo'), ['Guardar producto']],
  ['12e Llegó mercadería', () => abrirComoVendedor(servidor, `/llegada/${LECHE.id}`), []],
  ['16d Resumen', () => abrirComoVendedor(servidor, '/resumen'), []],
  ['18h Ajustes', () => abrirComoVendedor(servidor, '/ajustes'), []],
  [
    '«Cuenta» de quien no tiene celular',
    async () => {
      await abrirComoVendedor(servidor, `/cuenta/${JULIO.id}`);
      await seLee(T.paraRecordarle);
    },
    ['Registrar pago'],
  ],
  [
    'una del dueño, por un enlace',
    async () => {
      await abrirComoVendedor(servidor, '/gastos');
      await seLee(MENSAJE.soloDueno);
    },
    ['Volver'],
  ],
  [
    'la tarjeta de «Solo ver»',
    async () => {
      servidor.vence(VENCIDA);
      await abrirComoVendedor(servidor);
      await seLee(PLAN.noEsDueno);
    },
    [PLAN.probar],
  ],
  [
    '«Inicio», recién entró con su código',
    async () => {
      // El más largo: 40 letras, en dos renglones.
      BODEGA.nombre = 'Bodega y Librería Santa Rosa de la Unión';
      servidor.crearCodigo(MARIA.celular, CODIGO, EL_28);
      await arrancar(EL_28, '/crear-pin');
      await escribir(TEXTO_021.celular, MARIA.celular);
      await escribir(TEXTO_021.codigo, CODIGO);
      await escribir(TEXTO_021.pin, '135790');
      await escribir(TEXTO_021.repite, '135790');
      await pulsar(TEXTO_021.boton);
      await seLee(T.yaVale);
    },
    [],
  ],
];

const DE_AFUERA: Estado[] = [
  ['01d Bienvenida', () => arrancar(EL_28), ['Empezar', 'Ya tengo cuenta', T.tengoUnCodigo]],
  [
    '43 Olvidé mi PIN',
    async () => {
      await arrancar(EL_28, '/pin-olvidado');
      await seLee(T.eresVendedor);
    },
    [TEXTO_021.escribir],
  ],
];
const TODOS = [...DEL_DUENO, ...DEL_VENDEDOR, ...DE_AFUERA];

describe.each([
  [360, 640, 1],
  [360, 640, 1.3],
  [360, 800, 1],
  [360, 800, 1.3],
  [390, 844, 1],
] as const)('en %i × %i, letra × %d', (width, height, letra) => {
  beforeEach(() => medir(width, height, letra));

  it.each(TODOS)('%s: se llega a todo, y nada chico ni tapado', async (nombre, poner) => {
    await poner();
    await avanzar(300);
    if (/^(49|51)/.test(nombre)) {
      // La casilla del PIN no pinta lo que se escribe: lo muestran sus puntos.
      expect(contrasteBajo().filter((bajo) => !bajo.startsWith('casilla'))).toEqual([]);
      expect([tocablesChicos(), letrasChicas(), tapados()]).toEqual([[], [], []]);
    } else cumpleLosLimites();
    expect(avisosTapados()).toEqual([]);
  });
});

describe.each([
  [360, 640],
  [360, 800],
])('en %i × %i, sin desplazar', (width, height) => {
  it.each(TODOS.filter(([, , seVen]) => seVen.length))(
    '%s: sus botones se ven enteros',
    async (_, poner, seVen) => {
      medir(width, height);
      await poner();
      await avanzar(300);
      const faltan: string[] = [];
      for (const nombre of seVen) {
        const puntos = seEscondeBajoLaBarra(await boton(nombre));
        if (puntos > 0) faltan.push(`${String(nombre)}: ${puntos}`);
      }
      expect(faltan).toEqual([]);
    },
  );
});
