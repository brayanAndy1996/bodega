// CA-16, CA-18, CA-19, CA-24 y los límites de siempre (spec 014; plan.md, «Pantallas»; docs/diseno 01c, 20c
// y 24c): «Ingreso» y la bienvenida con ventas en el celular, y «Ventas por enviar», estado por estado. A 360 × 640,
// 360 × 800 y 390 × 844, también con la letra grande: nada queda tapado y se llega a «Ingresar».
import { cumpleLosLimites, tapados } from '../clientes/tests/pantallas-pagos';
import { AJENA, cerrarApp } from '../productos/tests/catalogo';
import { contrasteBajo } from '../productos/tests/pantallas';
import { nombresEnOrden } from '../ventas/tests/anular';
import { seEscondePor, vaEnLoQueSeDesplaza } from '../ventas/tests/alturas';
import { escribirVentasDeLa006, idDeVenta } from '../ventas/tests/archivos';
import {
  celularCerrado,
  enIngreso,
  IDS,
  PASE,
  rechazada,
  SEIS,
  TEXTO_014 as T,
  unaDe,
} from '../ventas/tests/marcadas';
import { arrancar, boton, leido, pulsar, seLee } from '../ventas/tests/pantallas';
import { TEXTO_007 } from '../ventas/tests/sin-senal';
import { irA, TIENDA } from '../ventas/tests/ventas';
import {
  aLaVista,
  almacen,
  avanzar,
  guardarSesion,
  letrasChicas,
  llenarIngreso,
  MENSAJE,
  montosQueSeCortan,
  prepararCelular,
  tocable,
  tocablesChicos,
  TOKEN,
} from './tests/apoyo';
import { EL_23 } from './tests/celulares';
import {
  avisosTapados,
  dejarDeMedir,
  medir,
  NUMERO,
  PIN,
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
  servidor.productos = TIENDA;
});
afterEach(async () => {
  dejarDeMedir();
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

type Estado = [string, () => Promise<void>];

/** Cerrado con la app a la vista: encima de la tarjeta va el aviso más largo de por qué. */
async function conElAviso(alCerrar: () => void) {
  guardarSesion();
  almacen.set('pases', JSON.stringify([PASE]));
  escribirVentasDeLa006({ cola: SEIS });
  servidor.cortado = true;
  await arrancar(EL_23, '/inicio');
  await avanzar(1000);
  servidor.cerrarEste(MENSAJE.otroCelular);
  servidor.cortado = false;
  alCerrar();
  await avanzar(60_000);
  await seLee(MENSAJE.otroCelular);
}

const INGRESO: Estado[] = [
  [
    'enviando',
    async () => {
      celularCerrado(servidor);
      servidor.responder('vender', 'colgado');
      await enIngreso();
      await seLee(T.enviando(6));
    },
  ],
  [
    'sin conexión, con el aviso de por qué se cerró',
    async () => {
      await conElAviso(() => IDS.forEach((id) => servidor.trabadas.add(id)));
      await seLee(T.esperando(6));
    },
  ],
  [
    'al entrar, con el aviso',
    async () => {
      await conElAviso(() => servidor.olvidarToken(TOKEN));
      await seLee(T.alEntrar(6));
    },
  ],
  [
    'listo, con el aviso',
    async () => {
      await conElAviso(() => {});
      await seLee(T.listo(6));
    },
  ],
  [
    'una no aceptada',
    async () => {
      celularCerrado(servidor, [rechazada(8)]);
      await enIngreso();
      await seLee(T.noEntro);
    },
  ],
  [
    'sin conexión, y al tocar «Ingresar» tampoco',
    async () => {
      celularCerrado(servidor);
      servidor.cortado = true;
      await enIngreso();
      await llenarIngreso(NUMERO, PIN);
      await pulsar('Ingresar');
      await seLee(T.esperando(6), MENSAJE.sinConexion);
    },
  ],
];

/** Una fila de la cola que el celular no puede leer. */
const ROTA = { ...SEIS[0]!, id: idDeVenta(70), lineas: [{ raro: true }] };
INGRESO.push([
  'listo, y una que no se pudo leer',
  async () => {
    celularCerrado(servidor, [ROTA, ...SEIS]);
    await enIngreso();
    await seLee(T.listo(6), T.noSeLeen);
  },
]);

/** El texto más largo de la tarjeta: seis pueden salir y dos no. */
const MAS_LARGO = T.esperandoYOtras(8, 6, 2);
const dosSinPase = () => [50, 51].forEach((n) => unaDe(AJENA.bodega.id, n));
INGRESO.push([
  'sin conexión, y otras que esperan que alguien entre, con el aviso',
  async () => {
    await conElAviso(() => {
      dosSinPase();
      IDS.forEach((id) => servidor.trabadas.add(id));
    });
    await seLee(MAS_LARGO);
  },
]);

/** 01c. En la bienvenida, `enIngreso` la deja a la vista. */
const BIENVENIDA: Estado[] = [
  [
    'enviando',
    async () => {
      celularCerrado(servidor);
      servidor.responder('vender', 'colgado');
      await enIngreso(EL_23, '/');
      await seLee(T.enviando(6));
    },
  ],
  [
    'sin conexión',
    async () => {
      celularCerrado(servidor);
      servidor.cortado = true;
      await enIngreso(EL_23, '/');
      await seLee(T.esperando(6));
    },
  ],
  [
    'al entrar, con una no aceptada',
    async () => {
      celularCerrado(servidor, [rechazada(8), ...SEIS]);
      servidor.olvidarToken(TOKEN);
      await enIngreso(EL_23, '/');
      await seLee(T.alEntrar(6), T.noEntro);
    },
  ],
  [
    'listo, y una que no se pudo leer',
    async () => {
      celularCerrado(servidor, [ROTA, ...SEIS]);
      await enIngreso(EL_23, '/');
      await seLee(T.listo(6), T.noSeLeen);
    },
  ],
];
BIENVENIDA.push([
  'sin conexión, otras que esperan que alguien entre, y una no aceptada',
  async () => {
    celularCerrado(servidor, [rechazada(8), ...SEIS]);
    dosSinPase();
    servidor.cortado = true;
    await enIngreso(EL_23, '/');
    await seLee(MAS_LARGO, T.noEntro);
  },
]);
/** La tarjeta de la nube. */
const laTarjeta = () => {
  const esa = aLaVista().filter((e) =>
    /^(Enviando|Faltan enviar|Listo\.)/.test(String(e.props.accessibilityLabel ?? '')),
  );
  expect(esa).toHaveLength(1);
  return esa[0]!;
};

const YA = 'Esta venta ya se había guardado con otros datos. Vale la primera.';
const yaEstaba = (n: number) =>
  ({ ...rechazada(n, { rechazo: YA }), enCuentas: true }) as ReturnType<typeof rechazada>;
const POR_ENVIAR: Estado[] = [
  [
    'sin sesión: una que no entró y otra que ya estaba',
    async () => {
      celularCerrado(servidor, [rechazada(8), yaEstaba(9)]);
      await enIngreso(EL_23, '/por-enviar');
      await seLee(MENSAJE.fueraDePlazo, T.yaEstabaSinSesion);
    },
  ],
  [
    'sin sesión y sin conexión: seis por enviar',
    async () => {
      celularCerrado(servidor);
      servidor.cortado = true;
      await enIngreso(EL_23, '/por-enviar');
      await seLee('Faltan enviar 6 ventas');
    },
  ],
  [
    'sin sesión: seis pueden salir y dos no, y se tocó sin conexión',
    async () => {
      celularCerrado(servidor);
      dosSinPase();
      servidor.cortado = true;
      await enIngreso(EL_23, '/por-enviar');
      await pulsar('Enviar ahora');
      await seLee(T.salenSeisDeOcho, TEXTO_007.todaviaNo);
    },
  ],
  [
    'sin sesión: ninguna puede salir',
    async () => {
      celularCerrado(servidor, SEIS, []);
      await enIngreso(EL_23, '/por-enviar');
      await seLee(T.ningunaSale);
    },
  ],
  [
    'con sesión: una que ya estaba y otras por enviar',
    async () => {
      guardarSesion();
      IDS.forEach((id) => servidor.trabadas.add(id));
      escribirVentasDeLa006({ cola: [yaEstaba(9), ...SEIS] });
      await enIngreso(EL_23, '/por-enviar');
      await seLee(T.yaEstaba, 'Faltan enviar 6 ventas');
      await boton(T.verLaQueVale);
    },
  ],
  [
    'con sesión: una por enviar, una que no entró y las de otra bodega',
    async () => {
      guardarSesion();
      servidor.trabadas.add(IDS[0]!);
      escribirVentasDeLa006({ cola: [rechazada(8), SEIS[0]!] });
      unaDe(AJENA.bodega.id, 50);
      unaDe(AJENA.bodega.id, 51);
      await enIngreso(EL_23, '/por-enviar');
      await seLee('Falta enviar 1 venta', T.noEntro.slice(0, 40), T.deOtras(2));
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
  [390, 844, GRANDE],
] as const;

describe.each(TAMANOS)('en %i × %i, letra × %d', (width, height, letra) => {
  beforeEach(() => medir(width, height, letra));

  it.each(INGRESO)('«Ingreso», %s: se llega a todo', async (_, poner) => {
    await poner();
    await avanzar(300);
    expect(tocablesChicos()).toEqual([]);
    expect(letrasChicas()).toEqual([]);
    expect(montosQueSeCortan()).toEqual([]);
    // La casilla del PIN no pinta lo que se escribe: lo muestran sus puntos.
    expect(contrasteBajo().filter((bajo) => !bajo.startsWith('casilla'))).toEqual([]);
    expect(tapados()).toEqual([]);
    expect(avisosTapados()).toEqual([]);
    expect(tapados(await boton('Ingresar'))).toEqual([]);
  });

  it.each(BIENVENIDA)('la bienvenida, %s: se llega a todo', async (_, poner) => {
    await poner();
    await avanzar(300);
    cumpleLosLimites();
    expect(avisosTapados()).toEqual([]);
    expect(tapados(await boton('Empezar'), await boton('Ya tengo cuenta'))).toEqual([]);
    // Nada flota: va en la misma columna que lo demás.
    expect(vaEnLoQueSeDesplaza(laTarjeta())).toBe(true);
  });

  it.each(POR_ENVIAR)('«Ventas por enviar», %s', async (_, poner) => {
    await poner();
    cumpleLosLimites();
    expect(avisosTapados()).toEqual([]);
    expect(tapados(await tocable('Volver'))).toEqual([]);
  });
});

describe.each([
  [360, 640],
  [360, 800],
  [390, 844],
])('en %i × %i, sin desplazar', (width, height) => {
  it.each(INGRESO)('«Ingreso», %s: «Ingresar» se ve entero', async (_, poner) => {
    medir(width, height);
    await poner();
    expect(seEscondePor(await boton('Ingresar'))).toBe(0);
  });

  it.each(BIENVENIDA)('la bienvenida, %s: los dos botones y la tarjeta', async (_, poner) => {
    medir(width, height);
    await poner();
    expect(seEscondePor(await boton('Empezar'))).toBe(0);
    expect(seEscondePor(await boton('Ya tengo cuenta'))).toBe(0);
    expect(seEscondePor(laTarjeta())).toBe(0);
  });
});

it('en 360 × 640, «¿Olvidaste tu PIN?» va debajo del botón, y abre «Olvidé mi PIN» al tocarlo', async () => {
  medir(360, 640);
  await INGRESO[1]![1]();
  const abajo = ['Ingresar', '¿Olvidaste tu PIN?', 'Crear mi bodega'];
  expect(nombresEnOrden().filter((nombre) => abajo.includes(nombre))).toEqual(abajo);
  expect(leido()).not.toContain('Escríbenos por WhatsApp');
  // Desde la 021 abre otra pantalla: ya no se despliega.
  await pulsar('¿Olvidaste tu PIN?');
  await seLee('Olvidé mi PIN', 'Escríbenos por WhatsApp desde el celular con el que te registraste.');
});
