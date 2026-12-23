// Las pantallas de la spec 007 (CA-29 de la 006 y RNF-09): tocables de 48, letra de 14, contraste
// 4.5, todo lo que se toca con nombre y ningún monto partido, a 390 × 844 y a 360 × 640. En el
// chico, además, lo que hace falta para seguir se ve sin desplazar.
import { screen } from 'expo-router/testing-library';
import { Dimensions } from 'react-native';

import {
  avanzar,
  letrasChicas,
  montosQueSeCortan,
  nombresTocables,
  prepararCelular,
  tocablesChicos,
  escribir,
} from '../acceso/tests/apoyo';
import { contrasteBajo } from '../productos/tests/pantallas';
import { falla } from '../tests/expo-sqlite';
import { seEscondePor } from './tests/alturas';
import {
  arrancar,
  boton,
  confirmar,
  irACobrar,
  pulsar,
  seLee,
  vender,
} from './tests/pantallas';
import {
  A_LAS_48,
  anotada,
  colaDe,
  conSenal,
  DOS_DIAS,
  idDeVenta,
  LUNES,
  noAceptada,
  sinSenal,
  TEXTO_007 as T,
  TRES_DIAS,
  tresVentas,
} from './tests/sin-senal';
import { GASEOSA, LECHE } from './tests/ventas';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  servidor = prepararCelular();
});
afterEach(() => {
  falla.sinEspacio = false;
  expect(servidor.violaciones).toEqual([]);
  jest.restoreAllMocks();
});

const HOY = Date.parse('2026-12-22T15:42:00Z');
const VISTO = HOY;
const RELOJ = { contacto: VISTO - 3_600_000, visto: VISTO };
const ATRASADA = VISTO - 11 * 60_000;

const porEnviar = (cola = [...tresVentas(HOY), noAceptada(4, HOY), anotada(5, HOY)]) =>
  sinSenal(servidor, HOY, { cola }, '/por-enviar');

type Caso = {
  nombre: string;
  abrir: () => Promise<unknown>;
  /** Lo que hace falta para seguir: textos o botones que se ven sin desplazar en el chico. */
  aLaVista?: (string | { boton: string | RegExp })[];
  /** Las casillas del PIN escriben transparente: los puntos se dibujan aparte. */
  conPin?: boolean;
};

const PANTALLAS: Caso[] = [
  {
    nombre: '24 por enviar, con una no aceptada',
    abrir: () => porEnviar([...tresVentas(HOY), noAceptada(4, HOY), anotada(5, HOY)]),
    aLaVista: [{ boton: 'Probar otra vez' }, { boton: 'Ya la anoté' }],
  },
  {
    nombre: '24 por enviar, sin conexión y con una abierta',
    abrir: async () => {
      await porEnviar(tresVentas(HOY));
      await pulsar('Enviar ahora');
      await seLee(T.todaviaNo);
      await pulsar(/S\/\s17\.00/);
    },
    aLaVista: [{ boton: 'Enviar ahora' }, T.todaviaNo],
  },
  {
    nombre: '24 la pregunta de «Ya la anoté»',
    abrir: async () => {
      await porEnviar([noAceptada(4, HOY)]);
      await pulsar('Ya la anoté');
    },
    aLaVista: [T.pregunta, { boton: 'Sí, ya la anoté' }, { boton: 'No' }],
  },
  {
    nombre: '24 con una trabada de hace días',
    abrir: async () => {
      servidor.trabadas.add(idDeVenta(1));
      await conSenal(servidor, HOY + 2 * 86_400_000, { cola: tresVentas(HOY).slice(0, 1) }, '/por-enviar');
      await seLee(T.avisale);
    },
  },
  {
    nombre: '24 vacía, con anotadas',
    abrir: () => porEnviar([anotada(5, HOY)]),
    aLaVista: [T.vacia],
  },
  {
    nombre: '02c por enviar y una no aceptada',
    abrir: () => sinSenal(servidor, HOY, { cola: [...tresVentas(HOY), noAceptada(4, HOY)] }),
    aLaVista: [{ boton: /Faltan enviar 3 ventas/ }, { boton: /no entró a tus cuentas/ }],
  },
  {
    nombre: '02c dos días',
    abrir: () => sinSenal(servidor, DOS_DIAS, { cola: tresVentas(LUNES) }),
    aLaVista: [{ boton: /Llevas 2 días sin internet/ }],
  },
  {
    nombre: '02c tres días',
    abrir: () => sinSenal(servidor, TRES_DIAS, { cola: colaDe(120, GASEOSA, LUNES) }),
    aLaVista: [T.tituloDias, T.textoDias, { boton: 'Probar de nuevo' }],
  },
  {
    nombre: '02c tres días, tras probar sin señal',
    abrir: async () => {
      await sinSenal(servidor, TRES_DIAS);
      await pulsar('Probar de nuevo');
      await seLee(T.todaviaNo);
    },
    aLaVista: [{ boton: 'Probar de nuevo' }],
  },
  {
    nombre: '02c el reloj',
    abrir: () =>
      sinSenal(servidor, ATRASADA, { conexion: RELOJ, cola: colaDe(120, GASEOSA, LUNES) }),
    aLaVista: [T.tituloReloj, { boton: 'Arreglar la hora' }, { boton: 'Probar de nuevo' }],
  },
  {
    nombre: '02c termina esta venta',
    abrir: () => sinSenal(servidor, TRES_DIAS, { aMedias: { cambio: TRES_DIAS - 60_000 } }),
    aLaVista: [T.termina, { boton: /^Ver venta(?!s)/ }],
  },
  {
    nombre: '03e Escanear, tres días',
    abrir: async () => {
      await sinSenal(servidor, TRES_DIAS, { cola: tresVentas(LUNES) });
      await pulsar('Escanear');
      await seLee(T.tituloDias);
    },
    aLaVista: [T.tituloDias, { boton: 'Probar de nuevo' }],
  },
  {
    nombre: '03e Escanear, el reloj',
    abrir: async () => {
      await sinSenal(servidor, ATRASADA, { conexion: RELOJ });
      await pulsar('Escanear');
      await seLee(T.tituloReloj);
    },
    aLaVista: [{ boton: 'Arreglar la hora' }, { boton: 'Probar de nuevo' }],
  },
  ...[
    ['08c Venta lista', HOY, T.guardada],
    ['08c Venta lista, desde las 48 horas', A_LAS_48 + 1000, 'Tienes hasta mañana'],
  ].map(([nombre, ahora, texto]) => ({
    nombre: nombre as string,
    abrir: async () => {
      await sinSenal(servidor, ahora as number);
      await vender([LECHE, 1]);
      await irACobrar();
      await confirmar();
      await seLee(texto as string);
    },
    aLaVista: [{ boton: 'Nueva venta' }],
  })),
  {
    nombre: '06b Cobrar con el celular lleno',
    abrir: async () => {
      await sinSenal(servidor, HOY);
      await vender([LECHE, 1]);
      await irACobrar();
      falla.sinEspacio = true;
      await pulsar('Confirmar venta');
      await pulsar('Confirmar venta');
      await seLee(T.noPuede);
    },
    aLaVista: [T.noPuede, { boton: 'Confirmar venta' }],
  },
  {
    nombre: '09e Productos',
    abrir: async () => {
      await sinSenal(servidor, HOY);
      await pulsar('Productos');
      await seLee('Precios y stock de');
    },
  },
  {
    nombre: '11d Producto nuevo',
    abrir: async () => {
      await sinSenal(servidor, HOY);
      await pulsar('Productos');
      await pulsar('Producto nuevo');
      await escribir('Nombre', 'Galletas de prueba');
      await seLee(T.necesitaGuardar);
    },
    aLaVista: [T.necesitaGuardar],
  },
  {
    nombre: '18c Ajustes con ventas por enviar, sin señal',
    abrir: async () => {
      await sinSenal(servidor, HOY, { cola: [...tresVentas(HOY), noAceptada(4, HOY)] });
      await pulsar('Ajustes');
      await seLee('Faltan enviar 3 ventas', T.noEntraron, T.necesitaSalir);
    },
    aLaVista: [{ boton: /Faltan enviar 3 ventas/ }],
  },
  {
    nombre: '22b Cambiar mi PIN',
    conPin: true,
    abrir: async () => {
      await sinSenal(servidor, HOY);
      await pulsar('Ajustes');
      await pulsar('Cambiar mi PIN');
      await seLee(T.necesitaPin);
    },
    aLaVista: [T.necesitaPin],
  },
  {
    nombre: '20 Ingreso',
    conPin: true,
    abrir: async () => {
      await arrancar(HOY, '/ingreso');
      await seLee(T.necesitaEntrar);
    },
  },
  {
    nombre: '19 Registro',
    conPin: true,
    abrir: async () => {
      await arrancar(HOY, '/registro');
      await seLee(T.necesitaCrear);
    },
  },
];

const TAMANOS = [
  [390, 844],
  [360, 640],
] as const;

describe.each(TAMANOS)('en %i × %i', (width, height) => {
  const antes = Dimensions.get('window');
  beforeEach(() => Dimensions.set({ window: { ...antes, width, height } }));
  afterEach(() => Dimensions.set({ window: antes }));

  it.each(PANTALLAS)(
    '$nombre: 48, letra 14, contraste 4.5, nombres, montos enteros y a la vista',
    async ({ abrir, aLaVista = [], conPin }) => {
      await abrir();
      await avanzar(300);
      const nombres = nombresTocables();
      expect(nombres.length).toBeGreaterThan(0);
      expect(nombres.filter((n) => !n)).toEqual([]);
      expect(tocablesChicos()).toEqual([]);
      expect(letrasChicas()).toEqual([]);
      expect(contrasteBajo().filter((c) => !(conPin && c === 'casilla: 1.00'))).toEqual([]);
      expect(montosQueSeCortan()).toEqual([]);
      const escondidos: string[] = [];
      for (const que of aLaVista) {
        const elemento =
          typeof que === 'string' ? screen.getByText(que) : await boton(que.boton);
        const sobra = seEscondePor(elemento);
        if (sobra > 0) {
          escondidos.push(`${typeof que === 'string' ? que : String(que.boton)}: ${sobra}`);
        }
      }
      expect(escondidos).toEqual([]);
    },
  );
});
