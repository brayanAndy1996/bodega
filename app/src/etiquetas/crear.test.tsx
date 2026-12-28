// Crear el PDF y compartirlo (spec 018): CA-16, y lo que puede salir mal. Textos de
// contrato/valores.md.
import { act, fireEvent, screen } from 'expo-router/testing-library';

import {
  almacen,
  avanzar,
  avisos,
  BODEGA,
  campo,
  error,
  fallas,
  MENSAJE,
  ocupados,
  OTRO_TOKEN,
  PDF,
  prepararCelular,
  type Respuesta,
  TOKEN,
  tocable,
  tocar,
} from '../acceso/tests/apoyo';
import {
  abrirEtiquetas,
  apagado,
  botonDeCrear,
  casillaDe,
  crear,
  cuantas,
  linea,
  PAN,
  paso,
  pedidosDeEtiquetas,
  poner,
  T,
} from './tests/apoyo';
import { ARCHIVO, disco, menu, prepararModulos } from './tests/modulos';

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
let registrado: unknown[][];
beforeEach(() => {
  servidor = prepararCelular();
  prepararModulos();
  registrado = [];
  for (const metodo of ['warn', 'error'] as const) {
    jest.spyOn(console, metodo).mockImplementation((...a) => void registrado.push(a));
  }
});
afterEach(() => {
  expect(servidor.violaciones).toEqual([]);
  expect(registrado).toEqual([]);
  jest.restoreAllMocks();
});

async function conDos() {
  const app = await abrirEtiquetas(servidor);
  await poner(PAN, '2');
  return app;
}
const DOS = 'Crear 2 etiquetas';

describe('CA-16 · crear', () => {
  it('guarda «Etiquetas.pdf» con lo que llegó y abre el menú de compartir', async () => {
    await conDos();
    await crear(DOS);
    expect(pedidosDeEtiquetas(servidor)).toHaveLength(1);
    expect(pedidosDeEtiquetas(servidor)[0]!.autorizacion).toBe(`Bearer ${TOKEN}`);
    expect([...disco.archivos]).toEqual([[ARCHIVO, PDF]]);
    expect(menu.abiertos).toEqual([
      {
        direccion: ARCHIVO,
        opciones: { mimeType: 'application/pdf', UTI: 'com.adobe.pdf' },
        contenido: PDF,
      },
    ]);
    expect(avisos()).toEqual([T.listo]);
    expect(screen.queryByText(/se imprimió|impres[oa]s?\b|imprimiendo/i)).toBeNull();
    expect(apagado(botonDeCrear(DOS))).toBe(false);
    expect(await cuantas(PAN)).toBe('2');
  });

  it('crear otra vez lo reemplaza: sigue uno solo', async () => {
    await conDos();
    await crear(DOS);
    servidor.responder('crear_etiquetas', { status: 200, texto: '%PDF-1.7 el segundo' });
    await crear(DOS);
    expect([...disco.archivos]).toEqual([[ARCHIVO, '%PDF-1.7 el segundo']]);
    expect(menu.abiertos.map((a) => a.contenido)).toEqual([PDF, '%PDF-1.7 el segundo']);
    expect(avisos()).toEqual([T.listo]);
  });

  it('mientras crea lo dice, no deja cambiar cantidades, y dos toques hacen un pedido', async () => {
    await conDos();
    const soltar = servidor.retener('crear_etiquetas');
    const boton = botonDeCrear(DOS);
    // Dos toques antes de que la pantalla se vuelva a dibujar: el mismo `onPress`, dos veces.
    const toque = boton.props.onClick as (e: object) => void;
    await act(() => {
      toque({ nativeEvent: {} });
      toque({ nativeEvent: {} });
    });
    await avanzar(300);
    expect(screen.getByText(T.creando)).toBeOnTheScreen();
    expect(ocupados()).toEqual([T.creando]);
    expect((await campo(casillaDe(PAN))).props.editable).toBe(false);
    expect(apagado(paso('Agregar una', PAN))).toBe(true);
    await fireEvent.press(botonDeCrear(T.creando));
    await avanzar(300);
    expect(pedidosDeEtiquetas(servidor)).toHaveLength(1);
    soltar('normal');
    await avanzar(300);
    expect(menu.abiertos).toHaveLength(1);
    expect(screen.queryByText(T.creando)).toBeNull();
    expect((await campo(casillaDe(PAN))).props.editable).toBe(true);
  });

  it('el aviso se quita al cambiar una cantidad o el tamaño', async () => {
    await conDos();
    await crear(DOS);
    await poner(PAN, '3');
    expect(avisos()).toEqual([]);
    await crear('Crear 3 etiquetas');
    expect(avisos()).toEqual([T.listo]);
    await fireEvent.press(screen.getByRole('radio', { name: 'Carta' }));
    expect(avisos()).toEqual([]);
  });
});

describe('cuando algo sale mal: lo dice, no comparte y deja probar otra vez', () => {
  const CASOS: [string, Respuesta, string][] = [
    ['una respuesta que no es PDF', { status: 200, texto: '<html>Portal del wifi</html>' }, T.sinRespuesta],
    ['un 200 vacío', { status: 200 }, T.sinRespuesta],
    ['un error que no es del contrato', { status: 500, texto: 'Internal Server Error' }, T.sinRespuesta],
    [
      '404',
      error(404, 'producto_no_existe', MENSAJE.productoNoExiste),
      'Ese producto ya no está en tu bodega.',
    ],
    [
      '422',
      error(422, 'etiquetas_invalidas', 'Puedes hacer de 1 a 200 etiquetas por vez.'),
      'Puedes hacer de 1 a 200 etiquetas por vez.',
    ],
    ['503', error(503, 'no_disponible', MENSAJE.noDisponible), MENSAJE.noDisponible],
  ];

  it.each(CASOS)('%s', async (_, respuesta, texto) => {
    await conDos();
    servidor.responder('crear_etiquetas', respuesta);
    await crear(DOS);
    expect(avisos()).toEqual([texto]);
    expect(menu.abiertos).toEqual([]);
    expect(disco.archivos.size).toBe(0);
    await crear(DOS);
    expect(avisos()).toEqual([T.listo]);
  });

  it('sin conexión con el servidor, con la lista ya bajada', async () => {
    await conDos();
    servidor.responder('crear_etiquetas', 'sin_conexion');
    await crear(DOS);
    expect(avisos()).toEqual([T.sinRespuesta]);
    expect(menu.abiertos).toEqual([]);
  });

  it('el servidor no contesta: a los 10 s lo dice', async () => {
    await conDos();
    servidor.responder('crear_etiquetas', 'colgado');
    await crear(DOS);
    expect(screen.getByText(T.creando)).toBeOnTheScreen();
    await avanzar(10_000);
    expect(avisos()).toEqual([T.sinRespuesta]);
  });

  it.each(['crear', 'escribir'] as const)('el celular no puede %s el archivo', async (falla) => {
    await conDos();
    disco.falla = falla;
    await crear(DOS);
    expect(avisos()).toEqual([T.sinEspacio]);
    expect(menu.abiertos).toEqual([]);
    disco.falla = null;
    await crear(DOS);
    expect(avisos()).toEqual([T.listo]);
  });

  it('el celular no puede compartir', async () => {
    await conDos();
    menu.disponible = false;
    await crear(DOS);
    expect(avisos()).toEqual([T.sinModulo]);
    expect(menu.abiertos).toEqual([]);
  });

  it('el menú de compartir falla', async () => {
    await conDos();
    menu.falla = true;
    await crear(DOS);
    expect(avisos()).toEqual([T.sinModulo]);
    expect(apagado(botonDeCrear(DOS))).toBe(false);
  });

  it('401: va al ingreso con lo que dijo el servidor, sin compartir', async () => {
    const app = await conDos();
    servidor.responder('crear_etiquetas', error(401, 'sesion_cerrada', MENSAJE.sesionCerrada));
    await crear(DOS);
    await avanzar(500);
    expect(app.getPathname()).toBe('/ingreso');
    expect(screen.getByText(MENSAJE.sesionCerrada)).toBeOnTheScreen();
    expect(almacen.has('sesion')).toBe(false);
    expect(menu.abiertos).toEqual([]);
    expect(disco.archivos.size).toBe(0);
  });

  it('401 y el celular no puede cerrar la sesión: lo dice', async () => {
    const app = await conDos();
    servidor.responder('crear_etiquetas', error(401, 'sesion_cerrada', MENSAJE.sesionCerrada));
    fallas.borrar.add('sesion');
    await crear(DOS);
    expect(app.getPathname()).toBe('/etiquetas');
    expect(avisos()).toEqual([MENSAJE.noPudoCerrar]);
    expect(apagado(botonDeCrear(DOS))).toBe(false);
  });
});

describe('lo que llega cuando ya no es de nadie', () => {
  it('se salió de la pantalla mientras creaba: ni archivo ni menú', async () => {
    const app = await conDos();
    const soltar = servidor.retener('crear_etiquetas');
    await crear(DOS);
    await tocar('Volver');
    await avanzar(300);
    soltar('normal');
    await avanzar(500);
    expect(app.getPathname()).toBe('/productos');
    expect(disco.archivos.size).toBe(0);
    expect(menu.abiertos).toEqual([]);
    expect(await tocable('Etiquetas')).toBeOnTheScreen();
  });

  it('se salió y llega un 401: no lo saca de donde está', async () => {
    const app = await conDos();
    const soltar = servidor.retener('crear_etiquetas');
    await crear(DOS);
    await tocar('Volver');
    await avanzar(300);
    soltar(error(401, 'sesion_cerrada', MENSAJE.sesionCerrada));
    await avanzar(500);
    expect(app.getPathname()).toBe('/productos');
  });

  it.each([
    ['entró otra persona', () => almacen.set('sesion', JSON.stringify({ token: OTRO_TOKEN, bodega: BODEGA }))],
    ['se cerró la sesión', () => almacen.delete('sesion')],
  ])('%s mientras creaba: ni archivo, ni menú, ni aviso', async (_, pasar) => {
    await conDos();
    const soltar = servidor.retener('crear_etiquetas');
    await crear(DOS);
    pasar();
    soltar('normal');
    await avanzar(500);
    expect(disco.archivos.size).toBe(0);
    expect(menu.abiertos).toEqual([]);
    expect(avisos()).toEqual([]);
  });

  it('lo que se pide lleva solo el tamaño y las cantidades', async () => {
    await conDos();
    await crear(DOS);
    const [pedido] = pedidosDeEtiquetas(servidor);
    expect(pedido!.metodo).toBe('POST');
    expect(pedido!.url).toMatch(/\/v1\/etiquetas$/);
    expect(JSON.parse(pedido!.texto)).toEqual({ tamano: 'a4', etiquetas: [linea(PAN, 2)] });
  });
});
