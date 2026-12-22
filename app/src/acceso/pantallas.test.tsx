// CA-15: las pantallas de docs/diseno/ (01b, 19, 20 y la tarjeta de 09), tamaños y nombres.
import { screen } from 'expo-router/testing-library';

import {
  abrirApp,
  campo,
  error,
  escribir,
  guardarSesion,
  irAIngreso,
  irARegistro,
  letrasChicas,
  llenarIngreso,
  llenarRegistro,
  MENSAJE,
  nombresTocables,
  prepararCelular,
  REGISTRO,
  tocable,
  tocablesChicos,
  tocar,
} from './tests/apoyo';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('./tests/apoyo')>('./tests/apoyo').almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('./tests/apoyo')>('./tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  servidor = prepararCelular();
});
afterEach(() => {
  expect(servidor.violaciones).toEqual([]);
  jest.restoreAllMocks();
});

type Pantalla = {
  nombre: string;
  abrir: () => Promise<unknown>;
  textos: string[];
  tocables: string[];
};

const textosRegistro = [
  'Crea tu bodega',
  '15 días gratis',
  'Sin tarjeta. Pruebas todo.',
  'Nombre de tu bodega',
  'Tu celular',
  '+51',
  'Con este número entrarás a la app.',
  'Crea un PIN de 6 números',
  'Repite el PIN',
  'No uses 123456, tu número ni números repetidos.',
  'Crear mi bodega',
  'Ya tengo cuenta',
];
const textosIngreso = ['Hola de nuevo', 'Tu celular', '+51', 'Tu PIN', '¿Olvidaste tu PIN?', 'Crear mi bodega'];

const PANTALLAS: Pantalla[] = [
  {
    nombre: '01b bienvenida',
    abrir: async () => {
      await abrirApp();
      await tocable('Empezar');
    },
    textos: [
      'Tu bodega, en tu celular',
      'Escanea, vende y lleva la cuenta de tu stock y tus fiados.',
      'Empezar',
      'Ya tengo cuenta',
      'Vende aunque se vaya el internet',
    ],
    tocables: ['Empezar', 'Ya tengo cuenta'],
  },
  {
    nombre: '19 registro',
    abrir: irARegistro,
    textos: textosRegistro,
    tocables: [
      'Volver',
      'Nombre de tu bodega',
      'Tu celular',
      'Crea un PIN de 6 números',
      'Repite el PIN',
      'Crear mi bodega',
      'Ya tengo cuenta',
    ],
  },
  {
    nombre: '19 registro con un error',
    abrir: async () => {
      await irARegistro();
      await llenarRegistro({ ...REGISTRO, repetido: '480217' });
      await tocar('Crear mi bodega');
      await screen.findByText(MENSAJE.pinDistintos);
    },
    textos: [MENSAJE.pinDistintos],
    tocables: ['Volver', 'Crear mi bodega'],
  },
  {
    nombre: '20 ingreso',
    abrir: irAIngreso,
    textos: textosIngreso,
    tocables: ['Volver', 'Tu celular', 'Tu PIN', 'Ingresar', 'Crear mi bodega'],
  },
  {
    nombre: '20 ingreso con un error',
    abrir: async () => {
      servidor.responder('ingresar', error(401, 'credenciales_invalidas', MENSAJE.credenciales));
      await irAIngreso();
      await llenarIngreso();
      await tocar('Ingresar');
      await screen.findByText(MENSAJE.credenciales);
    },
    textos: [MENSAJE.credenciales],
    tocables: ['Volver', 'Ingresar'],
  },
  {
    nombre: 'la lista de productos',
    abrir: async () => {
      guardarSesion();
      await abrirApp();
      await screen.findByText('Leche de ejemplo');
    },
    textos: ['Productos', 'Bodega inventada', 'Salir', 'Leche de ejemplo', 'Por unidad', 'S/ 4.50'],
    tocables: ['Salir'],
  },
  {
    nombre: 'la lista vacía',
    abrir: async () => {
      guardarSesion();
      servidor.productos = [];
      await abrirApp();
      await screen.findByText('Todavía no tienes productos.');
    },
    textos: ['Productos', 'Bodega inventada', 'Salir', 'Todavía no tienes productos.'],
    tocables: ['Salir'],
  },
];

describe.each(PANTALLAS)('CA-15 · $nombre', ({ abrir, textos, tocables }) => {
  it('tiene los textos del diseño', async () => {
    await abrir();
    for (const texto of textos) {
      expect(screen.queryAllByText(texto).length ? texto : `falta: ${texto}`).toBe(texto);
    }
  });

  it('lo que se toca mide 48 o más y tiene nombre para el lector de pantalla', async () => {
    await abrir();
    const nombres = nombresTocables();
    expect(nombres).toEqual(expect.arrayContaining(tocables));
    expect(nombres.filter((n) => !n)).toEqual([]);
    expect(tocablesChicos()).toEqual([]);
  });

  it('la letra mide 14 o más', async () => {
    await abrir();
    expect(letrasChicas()).toEqual([]);
  });
});

describe('CA-15 · como en el diseño', () => {
  it.each([
    ['19 registro', irARegistro],
    ['20 ingreso', irAIngreso],
  ])('en %s, «Volver» regresa a la bienvenida', async (_, abrir) => {
    await abrir();
    await tocar('Volver');
    expect(await tocable('Empezar')).toBeOnTheScreen();
  });

  it('del registro se pasa al ingreso y del ingreso al registro', async () => {
    await irARegistro();
    await tocar('Ya tengo cuenta');
    await campo('Tu PIN');
    expect(screen.getByText('Hola de nuevo')).toBeOnTheScreen();
    await tocar('Crear mi bodega');
    await campo('Repite el PIN');
    expect(screen.getByText('Crea tu bodega')).toBeOnTheScreen();
  });

  it('«¿Olvidaste tu PIN?» explica cómo pedir uno nuevo, sin llamar al servidor', async () => {
    const ayuda =
      'Escríbenos por WhatsApp desde tu número registrado y te enviaremos un PIN nuevo.';
    await irAIngreso();
    if (!screen.queryByText(ayuda)) await tocar('¿Olvidaste tu PIN?');
    expect(await screen.findByText(ayuda)).toBeOnTheScreen();
    expect(letrasChicas()).toEqual([]);
    expect(servidor.pedidos).toEqual([]);
  });

  it('los PIN se escriben ocultos y con teclado de números', async () => {
    await irARegistro();
    for (const etiqueta of ['Crea un PIN de 6 números', 'Repite el PIN']) {
      await escribir(etiqueta, '480216');
      const casilla = await campo(etiqueta);
      expect(casilla.props.secureTextEntry).toBe(true);
      expect(['number-pad', 'numeric']).toContain(casilla.props.keyboardType ?? casilla.props.inputMode);
    }
    await tocar('Ya tengo cuenta');
    const casilla = await campo('Tu PIN');
    expect(casilla.props.secureTextEntry).toBe(true);
    expect(['number-pad', 'numeric']).toContain(casilla.props.keyboardType ?? casilla.props.inputMode);
  });
});
