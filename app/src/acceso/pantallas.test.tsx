// CA-15 (002): las pantallas de docs/diseno/ (01b, 19, 20 y la tarjeta de 09), tamaños y nombres.
// Las mismas medidas en las de la 003 (18b, 21 y 22), y CA-20: cómo se ve el celular.
import { fireEvent, screen } from 'expo-router/testing-library';

import {
  abrirApp,
  avanzar,
  bloqueo,
  BODEGA,
  campo,
  error,
  escribir,
  escrito,
  guardarSesion,
  irAAjustes,
  irALaLista,
  irACambiarPin,
  irAIngreso,
  irARegistro,
  letrasChicas,
  llenarCambio,
  llenarIngreso,
  llenarRegistro,
  MENSAJE,
  nombresTocables,
  OTRO_TOKEN,
  pasesGuardados,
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

const textosAjustes = [
  'Ajustes',
  'Tus datos están guardados en internet',
  'Si pierdes o cambias tu celular, entra con tu número y tu PIN.',
  'Bodega inventada',
  'Nombre de tu bodega',
  'Cambiar mi PIN',
  'Te pedirá el PIN de ahora',
  'Salir',
  'Para volver necesitas tu celular y tu PIN',
  'La app se abre sin pedir tu PIN. Ponle clave a la pantalla de tu celular.',
];
const textosCambio = [
  'Cambiar mi PIN',
  'Tu PIN de ahora',
  'Tu PIN nuevo',
  'No uses 123456, tu número ni números repetidos.',
  'Repite tu PIN nuevo',
  'Tus otros celulares tendrán que entrar con el PIN nuevo.',
];
const textosBloqueo = [
  'Ingresar',
  'Espera un momento',
  MENSAJE.demasiados,
  '¿Usas la app en otro celular? Desde ese puedes entrar.',
  '¿Olvidaste tu PIN?',
];

async function bloquearse(segundos: number) {
  servidor.responder('ingresar', bloqueo(segundos));
  await irAIngreso();
  await llenarIngreso();
  await tocar('Ingresar');
  await screen.findByText('Espera un momento');
}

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
      await irALaLista();
      await screen.findByText('Leche inventada');
    },
    textos: ['Productos', 'Bodega inventada', 'Inicio', 'Leche inventada', 'Sin contar', 'S/ 4.50'],
    // 006: la barra es «Inicio», «Escanear» y «Productos»; «Ajustes» está en «Inicio».
    tocables: ['Inicio', 'Productos', 'Escanear', 'Producto nuevo'],
  },
  {
    nombre: 'la lista vacía',
    abrir: async () => {
      guardarSesion();
      servidor.productos = [];
      await abrirApp();
      await irALaLista();
      await screen.findByText('Todavía no tienes productos.');
    },
    textos: ['Productos', 'Bodega inventada', 'Inicio', 'Todavía no tienes productos.'],
    tocables: ['Inicio', 'Productos', 'Escanear', 'Producto nuevo', 'Agregar producto'],
  },
  {
    nombre: '18b ajustes',
    abrir: async () => {
      guardarSesion();
      await irAAjustes();
    },
    textos: textosAjustes,
    tocables: ['Volver', 'Cambiar mi PIN', 'Salir'],
  },
  {
    nombre: '18b ajustes con un aviso',
    abrir: async () => {
      guardarSesion();
      servidor.responder('salir', 'sin_conexion');
      await irAAjustes();
      await tocar('Salir');
      await screen.findByText(MENSAJE.sinConexion);
    },
    textos: [MENSAJE.sinConexion],
    tocables: ['Volver', 'Cambiar mi PIN', 'Salir'],
  },
  {
    nombre: '18b ajustes tras cambiar el PIN',
    abrir: async () => {
      guardarSesion();
      await irACambiarPin();
      await llenarCambio();
      await tocar('Cambiar mi PIN');
      await screen.findByText(MENSAJE.pinCambiado);
    },
    textos: [MENSAJE.pinCambiado, 'Ajustes'],
    tocables: ['Volver', 'Cambiar mi PIN', 'Salir'],
  },
  {
    nombre: '22 cambiar PIN',
    abrir: async () => {
      guardarSesion();
      await irACambiarPin();
    },
    textos: textosCambio,
    tocables: ['Volver', 'Tu PIN de ahora', 'Tu PIN nuevo', 'Repite tu PIN nuevo', 'Cambiar mi PIN'],
  },
  {
    nombre: '22 cambiar PIN con un error',
    abrir: async () => {
      guardarSesion();
      await irACambiarPin();
      await llenarCambio('480216', '135790', '135791');
      await tocar('Cambiar mi PIN');
      await screen.findByText(MENSAJE.pinNuevosDistintos);
    },
    textos: [MENSAJE.pinNuevosDistintos],
    tocables: ['Volver', 'Cambiar mi PIN'],
  },
  {
    nombre: '21 celular bloqueado',
    abrir: () => bloquearse(900),
    textos: [...textosBloqueo, 'Podrás probar otra vez en 15 minutos.'],
    tocables: ['Volver'],
  },
  {
    nombre: '21 celular bloqueado, al terminar la espera',
    abrir: async () => {
      await bloquearse(60);
      await avanzar(62_000);
    },
    textos: [...textosBloqueo, 'Ya puedes probar otra vez.', 'Probar de nuevo'],
    tocables: ['Volver', 'Probar de nuevo'],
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

  // Desde la 021 abre otra pantalla: ya no se despliega. Lo que dice ahí, en `pin-olvidado.test.tsx`.
  it('«¿Olvidaste tu PIN?» lleva a cómo crear uno nuevo; antes de tocarlo no se llama al servidor', async () => {
    await irAIngreso();
    expect(servidor.pedidos).toEqual([]);
    expect(screen.queryByText(/te enviaremos un PIN nuevo/)).toBeNull();
    await tocar('¿Olvidaste tu PIN?');
    expect(await screen.findByRole('header', { name: 'Olvidé mi PIN' })).toBeOnTheScreen();
    expect(letrasChicas()).toEqual([]);
    expect(servidor.pedidos.map(({ operacion }) => operacion)).toEqual(['ayuda']);
  });

  it('en Inicio, «Ajustes» reemplaza a «Salir», y en la lista no está ninguno', async () => {
    guardarSesion();
    await abrirApp();
    const sinSalir = () => {
      expect(screen.queryByText('Salir')).toBeNull();
      expect(screen.queryByRole('button', { name: 'Salir' })).toBeNull();
    };
    expect(await tocable('Ajustes')).toBeOnTheScreen();
    sinSalir();
    await irALaLista();
    await screen.findByText('Leche inventada');
    sinSalir();
    expect(screen.queryByRole('button', { name: 'Ajustes' })).toBeNull();
  });

  it('«Volver» regresa de cambiar PIN a Ajustes, y de Ajustes a la lista', async () => {
    guardarSesion();
    await irACambiarPin();
    await tocar('Volver');
    expect(await screen.findByText('Te pedirá el PIN de ahora')).toBeOnTheScreen();
    await tocar('Volver');
    await irALaLista();
    expect(await screen.findByText('Leche inventada')).toBeOnTheScreen();
    expect(screen.getByRole('header', { name: 'Productos' })).toBeOnTheScreen();
    expect(servidor.de('cambiar_pin')).toEqual([]);
  });

  it('en cambiar PIN, los tres se escriben ocultos y con teclado de números', async () => {
    guardarSesion();
    await irACambiarPin();
    for (const etiqueta of ['Tu PIN de ahora', 'Tu PIN nuevo', 'Repite tu PIN nuevo']) {
      await escribir(etiqueta, '480216');
      const casilla = await campo(etiqueta);
      expect(casilla.props.secureTextEntry).toBe(true);
      expect(['number-pad', 'numeric']).toContain(casilla.props.keyboardType ?? casilla.props.inputMode);
    }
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

// En un celular, al pasar a otro campo llegan los dos eventos.
async function salirDelCampo(etiqueta: string) {
  const casilla = await campo(etiqueta);
  const text = casilla.props.value as string;
  await fireEvent(casilla, 'blur', { nativeEvent: { text } });
  await fireEvent(casilla, 'endEditing', { nativeEvent: { text } });
}

describe.each([
  ['registro', irARegistro],
  ['ingreso', irAIngreso],
])('CA-20 (003) · el celular en el %s', (_, abrir) => {
  it.each(['987654321', '98 7654321', '987-654-321', ' 987 654 321 '])(
    'escrito «%s», al salir del campo se ve «987 654 321»',
    async (celular) => {
      await abrir();
      await escribir('Tu celular', celular);
      // Mientras se escribe no se toca.
      expect(await escrito('Tu celular')).toBe(celular);
      await salirDelCampo('Tu celular');
      expect(await escrito('Tu celular')).toBe('987 654 321');
      await salirDelCampo('Tu celular');
      expect(await escrito('Tu celular')).toBe('987 654 321');
    },
  );

  it('a medio escribir no pierde cifras', async () => {
    await abrir();
    await escribir('Tu celular', '98765');
    await salirDelCampo('Tu celular');
    expect(String(await escrito('Tu celular')).replace(/ /g, '')).toBe('98765');
  });
});

it('CA-20 (003) · ya agrupado, se ingresa con ese número y se guarda su pase', async () => {
  await irAIngreso();
  await llenarIngreso('987654321');
  await salirDelCampo('Tu celular');
  await tocar('Ingresar');
  await irALaLista();
  await screen.findByText('Leche inventada');
  const cuerpo = servidor.de('ingresar')[0]!.cuerpo!;
  expect(cuerpo.celular!.replace(/ /g, '')).toBe('987654321');
  expect(pasesGuardados()).toStrictEqual([['987654321', OTRO_TOKEN, BODEGA.id]]);
});
