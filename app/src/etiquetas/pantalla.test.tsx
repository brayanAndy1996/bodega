// 13b «Etiquetas» (spec 018): CA-14, CA-15, CA-18 y CA-23. Textos de contrato/valores.md.
import { act, fireEvent, screen } from 'expo-router/testing-library';
import { DeviceEventEmitter, Dimensions } from 'react-native';

import {
  abrirApp,
  almacen,
  avanzar,
  avisos,
  BODEGA,
  campo,
  error,
  guardarSesion,
  letrasChicas,
  MENSAJE,
  montosQueSeCortan,
  nombresTocables,
  prepararCelular,
  tocable,
  tocablesChicos,
  tocar,
} from '../acceso/tests/apoyo';
import {
  abrirDetalle,
  abrirEn,
  contrasteBajo,
  reabrirSinInternet,
  TEXTO,
} from '../productos/tests/pantallas';
import { conControl, unProducto } from '../productos/tests/datos';
import { desdeAbajo, seEscondePor, tapadoPor, vaEnLoQueSeDesplaza } from '../ventas/tests/alturas';
import { leido } from '../ventas/tests/pantallas';
import {
  abrirEtiquetas,
  apagado,
  ARROZ,
  BODEGUITA,
  botonDeCrear,
  casillaDe,
  crear,
  cuantas,
  cuerpoDe,
  FABRICA,
  HUEVO,
  linea,
  PAN,
  paso,
  pedidosDeEtiquetas,
  poner,
  T,
} from './tests/apoyo';
import { menu, prepararModulos } from './tests/modulos';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);
jest.mock('expo-file-system', () =>
  jest.requireActual<typeof import('./tests/modulos')>('./tests/modulos').archivos,
);
jest.mock('expo-sharing', () =>
  jest.requireActual<typeof import('./tests/modulos')>('./tests/modulos').compartir,
);

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  servidor = prepararCelular();
  prepararModulos();
});
afterEach(() => {
  expect(servidor.violaciones).toEqual([]);
  jest.restoreAllMocks();
});

const casillas = () =>
  screen
    .queryAllByLabelText(/^Cuántas etiquetas de /)
    .map((c) => [c.props.accessibilityLabel as string, c.props.value as string]);

describe('CA-14 · la lista', () => {
  it('se abre desde «Productos», con los códigos de la app, por nombre y en 0', async () => {
    const app = await abrirEtiquetas(servidor);
    expect(app.getPathname()).toBe('/etiquetas');
    expect(screen.getByRole('header', { name: 'Etiquetas' })).toBeOnTheScreen();
    expect(screen.getByText(T.intro)).toBeOnTheScreen();
    expect(screen.getByText(T.propios)).toBeOnTheScreen();
    expect(screen.queryByText(T.este)).toBeNull();
    expect(casillas()).toEqual([
      ['Cuántas etiquetas de Arroz a granel', '0'],
      ['Cuántas etiquetas de Huevo suelto', '0'],
      ['Cuántas etiquetas de Pan francés', '0'],
    ]);
    expect(screen.queryByLabelText(casillaDe(FABRICA))).toBeNull();
    expect(apagado(botonDeCrear(T.crearNada))).toBe(true);
    await crear(T.crearNada);
    expect(pedidosDeEtiquetas(servidor)).toEqual([]);
  });

  it('cada fila dice su precio; por kilo, «el kilo»', async () => {
    await abrirEtiquetas(servidor);
    // En la fila y en la muestra de arriba.
    expect(screen.getAllByText(/^S\/\s3\.50 el kilo$/).length).toBeGreaterThan(0);
    expect(screen.getAllByText(/^S\/\s0\.30$/).length).toBeGreaterThan(0);
    expect(screen.getAllByText(/^S\/\s0\.50$/).length).toBeGreaterThan(0);
    expect(screen.queryByText(/0\.30 el kilo/)).toBeNull();
  });

  it('con 12, 8 y 4 dice «Crear 24 etiquetas» y las pide en el orden en que se ven', async () => {
    await abrirEtiquetas(servidor);
    await poner(PAN, '4');
    await poner(ARROZ, '12');
    await poner(HUEVO, '8');
    await crear('Crear 24 etiquetas');
    expect(cuerpoDe(servidor)).toEqual({
      tamano: 'a4',
      etiquetas: [linea(ARROZ, 12), linea(HUEVO, 8), linea(PAN, 4)],
    });
  });

  it('con una dice «Crear 1 etiqueta»; las de 0 no van', async () => {
    await abrirEtiquetas(servidor);
    await fireEvent.press(paso('Agregar una', HUEVO));
    expect(await cuantas(HUEVO)).toBe('1');
    await crear('Crear 1 etiqueta');
    expect(cuerpoDe(servidor)).toEqual({ tamano: 'a4', etiquetas: [linea(HUEVO, 1)] });
  });

  it('«Quitar una» y «Agregar una», de 0 a 200', async () => {
    await abrirEtiquetas(servidor);
    expect(apagado(paso('Quitar una', PAN))).toBe(true);
    await fireEvent.press(paso('Quitar una', PAN));
    expect(await cuantas(PAN)).toBe('0');
    await fireEvent.press(paso('Agregar una', PAN));
    await fireEvent.press(paso('Agregar una', PAN));
    await fireEvent.press(paso('Quitar una', PAN));
    expect(await cuantas(PAN)).toBe('1');
    await poner(PAN, '199');
    await fireEvent.press(paso('Agregar una', PAN));
    expect(await cuantas(PAN)).toBe('200');
    expect(apagado(paso('Agregar una', PAN))).toBe(true);
    await fireEvent.press(paso('Agregar una', PAN));
    expect(await cuantas(PAN)).toBe('200');
  });

  it('la casilla admite solo cifras, hasta 200, y vacía vale 0', async () => {
    await abrirEtiquetas(servidor);
    for (const [escrito, queda] of [
      ['007', '7'],
      ['1a2', '12'],
      ['-3', '3'],
      ['4.5', '45'],
      ['201', '45'],
      ['1000', '45'],
      ['200', '200'],
      ['', ''],
    ] as const) {
      await poner(PAN, escrito);
      expect([escrito, await cuantas(PAN)]).toEqual([escrito, queda]);
    }
    expect(apagado(botonDeCrear(T.crearNada))).toBe(true);
    await fireEvent(await campo(casillaDe(PAN)), 'blur');
    expect(await cuantas(PAN)).toBe('0');
  });

  it('200 justo se puede; con 201 lo avisa y apaga el botón, y al bajar vuelve', async () => {
    await abrirEtiquetas(servidor);
    await poner(PAN, '100');
    await poner(ARROZ, '100');
    expect(apagado(botonDeCrear('Crear 200 etiquetas'))).toBe(false);
    expect(screen.queryByText(T.mas)).toBeNull();
    await poner(HUEVO, '1');
    expect(screen.getByText(T.mas)).toBeOnTheScreen();
    expect(apagado(botonDeCrear('Crear 201 etiquetas'))).toBe(true);
    await crear('Crear 201 etiquetas');
    expect(pedidosDeEtiquetas(servidor)).toEqual([]);
    await fireEvent.press(paso('Quitar una', HUEVO));
    expect(screen.queryByText(T.mas)).toBeNull();
    await crear('Crear 200 etiquetas');
    expect(cuerpoDe(servidor)).toEqual({
      tamano: 'a4',
      etiquetas: [linea(ARROZ, 100), linea(PAN, 100)],
    });
  });

  it('las cantidades no se guardan al salir de la pantalla', async () => {
    const app = await abrirEtiquetas(servidor);
    await poner(PAN, '12');
    await tocar('Volver');
    await avanzar(300);
    expect(app.getPathname()).toBe('/productos');
    await tocar('Etiquetas');
    await avanzar(300);
    expect(await cuantas(PAN)).toBe('0');
    expect([...almacen.values()].join()).not.toContain(PAN.id);
  });

  it('cada tamaño dice cuántas entran', async () => {
    await abrirEtiquetas(servidor);
    const marcados = () =>
      screen.getAllByRole('radio').map((r) => [r.props.accessibilityLabel, r.props.accessibilityState] as unknown[]);
    expect(marcados()).toEqual([
      ['Hoja A4', { checked: true }],
      ['Carta', { checked: false }],
      ['Etiquetera', { checked: false }],
    ]);
    expect(screen.getByText(T.a4)).toBeOnTheScreen();
    await fireEvent.press(screen.getByRole('radio', { name: 'Carta' }));
    expect(screen.getByText(T.carta)).toBeOnTheScreen();
    expect(screen.queryByText(T.a4)).toBeNull();
    await fireEvent.press(screen.getByRole('radio', { name: 'Etiquetera' }));
    expect(screen.getByText(T.etiquetera)).toBeOnTheScreen();
    await avanzar(300);
    await poner(PAN, '2');
    await crear('Crear 2 etiquetas');
    expect(cuerpoDe(servidor)).toEqual({ tamano: 'etiquetera', etiquetas: [linea(PAN, 2)] });
  });

  it('sin ningún código de la app lo dice, y no hay botón de crear', async () => {
    await abrirEtiquetas(servidor, [FABRICA]);
    expect(screen.getByText(T.sinCodigos)).toBeOnTheScreen();
    expect(screen.getByText(T.sinCodigosDetalle)).toBeOnTheScreen();
    expect(screen.queryByRole('button', { name: /^Crear/ })).toBeNull();
    expect(screen.queryByText(T.propios)).toBeNull();
  });

  it('sin ningún producto dice lo mismo que «Productos»', async () => {
    const app = await abrirEtiquetas(servidor, []);
    expect(screen.getByText(TEXTO.vacia)).toBeOnTheScreen();
    expect(screen.getByText(TEXTO.vaciaDetalle)).toBeOnTheScreen();
    await tocar('Agregar producto');
    await avanzar(300);
    expect(app.getPathname()).toBe('/producto/nuevo');
  });

  it('mientras baja la primera vez no dice que no hay códigos', async () => {
    guardarSesion();
    // La primera página trae solo el de fábrica; la segunda no llega.
    servidor.productos = [
      { ...FABRICA, version: 1 },
      { ...PAN, version: 2 },
    ];
    servidor.porPagina = 1;
    servidor.responder('listar_productos', 'normal', 'colgado');
    await abrirEn('/etiquetas');
    await avanzar(500);
    expect(screen.getByLabelText('Cargando')).toBeOnTheScreen();
    expect(screen.queryByText(T.sinCodigos)).toBeNull();
  });

  it('si no pudo cerrar la sesión, lo mismo que «Productos»', async () => {
    guardarSesion();
    almacen.set('sesion', JSON.stringify({ token: '0f'.repeat(32), bodega: BODEGA }));
    servidor.responder('listar_productos', error(401, 'sesion_cerrada', MENSAJE.sesionCerrada));
    const { fallas } = jest.requireActual<typeof import('../acceso/tests/apoyo')>(
      '../acceso/tests/apoyo',
    );
    fallas.borrar.add('sesion');
    await abrirEn('/etiquetas');
    await avanzar(500);
    expect(avisos()).toEqual([MENSAJE.noPudoCerrar]);
    expect(await tocable('Probar de nuevo')).toBeOnTheScreen();
    expect(screen.queryByRole('button', { name: /^Crear/ })).toBeNull();
  });
});

describe('CA-15 · «Imprimir etiqueta»', () => {
  async function desdeDetalle(producto: typeof PAN) {
    const app = await abrirDetalle(servidor, producto, BODEGUITA);
    await tocar('Imprimir etiqueta');
    await avanzar(300);
    return app;
  }

  it('uno de la app: va primero, en 1, y no se repite abajo', async () => {
    const app = await desdeDetalle(PAN);
    expect(app.getPathname()).toBe('/etiquetas');
    expect(app.getPathnameWithParams()).toBe(`/etiquetas?producto=${PAN.id}`);
    expect(screen.getByText(T.este)).toBeOnTheScreen();
    expect(casillas()).toEqual([
      ['Cuántas etiquetas de Pan francés', '1'],
      ['Cuántas etiquetas de Arroz a granel', '0'],
      ['Cuántas etiquetas de Huevo suelto', '0'],
    ]);
    expect(leido().indexOf(T.este)).toBeLessThan(leido().indexOf(T.propios));
    await poner(HUEVO, '3');
    await crear('Crear 4 etiquetas');
    expect(cuerpoDe(servidor)).toEqual({
      tamano: 'a4',
      etiquetas: [linea(PAN, 1), linea(HUEVO, 3)],
    });
  });

  it('también uno de fábrica', async () => {
    await desdeDetalle(FABRICA);
    expect(screen.getByText(T.este)).toBeOnTheScreen();
    expect(casillas()[0]).toEqual(['Cuántas etiquetas de Leche inventada', '1']);
    expect(casillas()).toHaveLength(4);
    await crear('Crear 1 etiqueta');
    expect(cuerpoDe(servidor)).toEqual({ tamano: 'a4', etiquetas: [linea(FABRICA, 1)] });
  });

  it('se puede bajar a 0 y sigue en 0', async () => {
    await desdeDetalle(FABRICA);
    await fireEvent.press(paso('Quitar una', FABRICA));
    expect(await cuantas(FABRICA)).toBe('0');
    expect(apagado(botonDeCrear(T.crearNada))).toBe(true);
    await poner(FABRICA, '');
    expect(await cuantas(FABRICA)).toBe('');
  });

  it('de fábrica y sin códigos propios: solo ese, sin el título de la lista', async () => {
    await abrirDetalle(servidor, FABRICA);
    await tocar('Imprimir etiqueta');
    await avanzar(300);
    expect(casillas()).toEqual([['Cuántas etiquetas de Leche inventada', '1']]);
    expect(screen.queryByText(T.propios)).toBeNull();
  });

  it('con un producto que el celular no tiene, se abre sin él', async () => {
    guardarSesion();
    servidor.productos = BODEGUITA;
    await abrirEn('/etiquetas?producto=no-existe');
    await avanzar(1000);
    expect(screen.queryByText(T.este)).toBeNull();
    expect(casillas().map(([, v]) => v)).toEqual(['0', '0', '0']);
  });
});

describe('CA-18 · sin internet', () => {
  it('se ve, el botón dice que lo necesita y no pide nada; con internet vuelve', async () => {
    guardarSesion();
    servidor.productos = BODEGUITA;
    await abrirApp();
    await tocar('Productos');
    await screen.findByText(PAN.nombre);
    await reabrirSinInternet(servidor);
    await tocar('Etiquetas');
    await avanzar(300);
    expect(screen.getByText(T.sinInternet)).toBeOnTheScreen();
    await poner(PAN, '5');
    expect(apagado(botonDeCrear('Crear 5 etiquetas'))).toBe(true);
    await crear('Crear 5 etiquetas');
    expect(pedidosDeEtiquetas(servidor)).toEqual([]);
    expect(menu.abiertos).toEqual([]);
    servidor.cortado = false;
    await avanzar(31_000);
    expect(screen.queryByText(T.sinInternet)).toBeNull();
    expect(apagado(botonDeCrear('Crear 5 etiquetas'))).toBe(false);
  });
});

describe('CA-23 y límites anteriores · medidas', () => {
  const antes = Dimensions.get('window');
  afterEach(() => {
    Dimensions.set({ window: antes });
  });
  const medir = (width: number, height: number) =>
    Dimensions.set({ window: { ...antes, width, height } });
  const LARGOS = [
    ...BODEGUITA,
    unProducto(7, {
      nombre: 'Mermelada de fresa con trozos de fruta y poca azúcar 320 g',
      codigo: conControl('200000000007'),
      precio: 9_999_999,
      se_vende_por: 'kilo',
    }),
  ];

  async function teclado() {
    await act(() => {
      medir(360, 640 - 240);
      DeviceEventEmitter.emit('keyboardDidShow', {
        endCoordinates: { screenX: 0, screenY: 400, width: 360, height: 240 },
      });
    });
    await avanzar(300);
  }

  it.each([
    [390, 844],
    [360, 640],
  ])('en %i × %i: 48, letra 14, contraste, nombres y montos enteros', async (w, h) => {
    medir(w, h);
    await abrirEtiquetas(servidor, LARGOS);
    await poner(PAN, '201');
    await poner(ARROZ, '200');
    await poner(HUEVO, '1');
    expect(nombresTocables().filter((n) => !n)).toEqual([]);
    expect(tocablesChicos()).toEqual([]);
    expect(letrasChicas()).toEqual([]);
    expect(contrasteBajo()).toEqual([]);
    expect(montosQueSeCortan()).toEqual([]);
  });

  it.each([
    ['con 3', '3', null],
    ['con más de 200', '200', T.mas],
  ])('CA-23 · a 360 × 640 con el teclado, %s: la casilla y el botón', async (_, cuanto, aviso) => {
    medir(360, 640);
    await abrirEtiquetas(servidor);
    await poner(ARROZ, cuanto);
    if (aviso) await poner(PAN, '1');
    const casilla = await campo(casillaDe(ARROZ));
    await fireEvent(casilla, 'focus');
    await teclado();
    const boton = botonDeCrear(aviso ? 'Crear 201 etiquetas' : 'Crear 3 etiquetas');
    // El botón va fijo: se ve sin desplazar. La casilla se puede llevar a lo que queda.
    expect(vaEnLoQueSeDesplaza(boton)).toBe(false);
    expect(tapadoPor(boton)).toBe(0);
    expect(seEscondePor(boton)).toBe(0);
    expect(tapadoPor(casilla)).toBe(0);
    const arriba = aviso ? screen.getByText(aviso) : boton;
    // Lo que queda sobre el pie alcanza para una fila entera (66).
    expect(400 - desdeAbajo(arriba).hasta).toBeGreaterThanOrEqual(66);
    if (aviso) expect(tapadoPor(screen.getByText(aviso))).toBe(0);
  });
});
