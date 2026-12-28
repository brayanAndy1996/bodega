// 38 Foto (spec 019, CA-15 y CA-18; contrato/valores.md, «Textos en la app»): la cámara, la galería,
// los permisos, lo que puede fallar y cómo se vuelve.
import { act, fireEvent, screen } from 'expo-router/testing-library';
import { Linking } from 'react-native';

import ajustesDeLaApp from '../../app.json';
import {
  avanzar,
  escribir,
  escrito,
  guardarSesion,
  nombresTocables,
  prepararCelular,
  tocable,
  tocar,
} from '../acceso/tests/apoyo';
import { cerrarApp } from '../productos/tests/catalogo';
import { abrirEn, abrirNuevo, camaraEncendida } from '../productos/tests/pantallas';
import { teclaAtras } from '../productos/tests/stock';
import { camara, permiso, tomadas } from '../tests/expo-camera';
import { apagado } from '../etiquetas/tests/apoyo';
import { elegirUna, enLaCaja, irAFoto, T, tomarUna, volver } from './tests/apoyo';
import { celular, enDisco, prepararModulos } from './tests/modulos';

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
jest.mock('expo-image-picker', () =>
  jest.requireActual<typeof import('./tests/modulos')>('./tests/modulos').selector,
);
jest.mock('expo-image-manipulator', () =>
  jest.requireActual<typeof import('./tests/modulos')>('./tests/modulos').achicador,
);
let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  jest.useFakeTimers();
  servidor = prepararCelular();
  prepararModulos();
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.restoreAllMocks();
});

const seLee = (texto: string) => screen.queryByText(texto) !== null;
/** Lo que se dice cuando algo salió mal, para ver que no se dicen dos cosas. */
const errores = () =>
  [T.noSeAbre, T.sinEspacio, T.sinModulo, T.camaraFalla, T.faltaPermiso, T.negadoSiempre].filter(seLee);

describe('CA-15 · la pantalla «Foto»', () => {
  it('sus textos y sus botones, con la cámara encendida', async () => {
    const app = await abrirNuevo(servidor);
    await irAFoto();
    expect(app.getPathname()).toBe('/foto');
    expect(screen.getByRole('header', { name: T.delProducto })).toBeOnTheScreen();
    expect(seLee(T.dentro)).toBe(true);
    expect(seLee(T.soloTuBodega)).toBe(true);
    expect(errores()).toEqual([]);
    expect(camaraEncendida()).toBe(true);
    expect(nombresTocables().sort()).toEqual(
      ['Volver', 'Prender la luz', T.tomar, T.galeria].sort(),
    );
  });

  it('la luz se prende y se apaga, y al salir se apaga la cámara', async () => {
    await abrirNuevo(servidor);
    await irAFoto();
    await tocar('Prender la luz');
    expect(camara.actual?.enableTorch).toBe(true);
    await tocar('Apagar la luz');
    expect(camara.actual?.enableTorch).toBe(false);
    await volver();
    expect(camaraEncendida()).toBe(false);
  });

  it('no lee códigos', async () => {
    await abrirNuevo(servidor);
    await irAFoto();
    expect(camara.actual).not.toBeNull();
    expect(camara.actual?.onBarcodeScanned).toBeUndefined();
  });

  it('la cámara toma sin guardar la original', async () => {
    const app = await abrirNuevo(servidor);
    await tomarUna();
    expect(app.getPathname()).toBe('/producto/nuevo');
    expect(tomadas.opciones).toEqual([expect.objectContaining({ pictureRef: true })]);
    expect(enLaCaja()).toBe(101);
    expect(enDisco()).toHaveLength(1);
  });

  it('mientras la prepara lo dice, con los dos botones apagados, y un segundo toque no hace nada', async () => {
    let seguir = () => {};
    celular.achicador.espera = new Promise((listo) => {
      seguir = listo;
    });
    const app = await abrirNuevo(servidor);
    await irAFoto();
    const boton = await tocable(T.tomar);
    await fireEvent.press(boton);
    await fireEvent.press(boton);
    await avanzar(300);
    expect(seLee(T.preparando)).toBe(true);
    for (const nombre of [T.tomar, T.galeria]) {
      expect([nombre, apagado(await tocable(nombre))]).toEqual([nombre, true]);
      await fireEvent.press(await tocable(nombre));
    }
    celular.achicador.espera = null;
    await act(() => seguir());
    await avanzar(500);
    expect(tomadas.opciones).toHaveLength(1);
    expect(celular.galeria.opciones).toEqual([]);
    expect(app.getPathname()).toBe('/producto/nuevo');
    expect(enLaCaja()).toBe(101);
  });

  it('quien se va mientras la prepara no deja ninguna foto suelta', async () => {
    const atras = teclaAtras();
    let seguir = () => {};
    celular.achicador.espera = new Promise((listo) => {
      seguir = listo;
    });
    const app = await abrirNuevo(servidor);
    await irAFoto();
    await tocar(T.tomar);
    await avanzar(300);
    await atras();
    celular.achicador.espera = null;
    await act(() => seguir());
    await avanzar(500);
    // Haya vuelto con ella o sin ella, no se salió del formulario ni quedó una que nadie ve.
    if (app.getPathname() === '/foto') await volver();
    expect(app.getPathname()).toBe('/producto/nuevo');
    expect(enDisco()).toHaveLength(enLaCaja() === null ? 0 : 1);
  });
});

describe('CA-15 · volver sin elegir', () => {
  const llenar = async () => {
    await abrirNuevo(servidor);
    await escribir('Nombre', 'Huevo suelto');
    await escribir('Precio de venta', '0.70');
  };
  const sigue = async () => {
    expect(await escrito('Nombre')).toBe('Huevo suelto');
    expect(await escrito('Precio de venta')).toBe('0.70');
  };

  it('«Volver» deja el formulario igual', async () => {
    await llenar();
    await irAFoto();
    await volver();
    await sigue();
    expect(enLaCaja()).toBeNull();
    await tocable(T.tomarOpcional);
  });

  it('cerrar la galería sin elegir se queda en «Foto», sin ningún error', async () => {
    celular.galeria.elige = null;
    await llenar();
    await elegirUna();
    expect(seLee(T.soloTuBodega)).toBe(true);
    expect(errores()).toEqual([]);
    expect(camaraEncendida()).toBe(true);
    await volver();
    await sigue();
  });

  it('con una ya elegida, volver sin cambiarla la deja', async () => {
    await llenar();
    await elegirUna();
    expect(enLaCaja()).toBe(1);
    await irAFoto(T.cambiar);
    await volver();
    expect(enLaCaja()).toBe(1);
    expect(enDisco()).toHaveLength(1);
    await sigue();
  });
});

it('CA-15 · abierta por un enlace, sin formulario detrás, va a «Inicio»', async () => {
  guardarSesion();
  const app = await abrirEn('/foto?uri=file:///pasajeros/ajena.jpg&foto=ajena');
  await avanzar(1500);
  // O va sola, o va al tocar «Volver».
  if (app.getPathname() === '/foto') await volver();
  expect(app.getPathname()).toBe('/inicio');
  expect(enDisco()).toEqual([]);
  expect(servidor.de('poner_foto')).toEqual([]);
});

it('CA-15 · el enlace, sin sesión, va a la bienvenida', async () => {
  const app = await abrirEn('/foto');
  await avanzar(1500);
  if (app.getPathname() === '/foto') await volver();
  await avanzar(500);
  expect(app.getPathname()).toBe('/');
});

describe('CA-18 · sin permiso de cámara', () => {
  it('lo dice, «Permitir cámara» lo pide, y se enciende', async () => {
    permiso.actual = 'negado';
    await abrirNuevo(servidor);
    await irAFoto();
    expect(errores()).toEqual([T.faltaPermiso]);
    expect(camaraEncendida()).toBe(false);
    expect(nombresTocables().sort()).toEqual(['Volver', T.permitir, T.galeria].sort());
    const pedidos = permiso.pedidos;
    await tocar(T.permitir);
    await avanzar(300);
    expect(permiso.pedidos).toBe(pedidos + 1);
    expect(camaraEncendida()).toBe(true);
    expect(errores()).toEqual([]);
    await tocable(T.tomar);
  });

  it('negado para siempre, manda a los ajustes del celular', async () => {
    const ajustes = jest.spyOn(Linking, 'openSettings').mockResolvedValue();
    permiso.actual = 'negado_siempre';
    await abrirNuevo(servidor);
    await irAFoto();
    expect(errores()).toEqual([T.negadoSiempre]);
    await tocar(T.ajustes);
    expect(ajustes).toHaveBeenCalledTimes(1);
  });

  it.each(['negado', 'negado_siempre'] as const)(
    'con el permiso «%s» se elige de la galería y se guarda',
    async (cual) => {
      permiso.actual = cual;
      permiso.respuesta = cual;
      const app = await abrirNuevo(servidor);
      await elegirUna();
      expect(app.getPathname()).toBe('/producto/nuevo');
      expect(enLaCaja()).toBe(1);
    },
  );

  it('la galería no pide permiso, no abre otra cámara y ofrece solo fotos', async () => {
    await abrirNuevo(servidor);
    await elegirUna();
    expect(celular.galeria.deMas).toEqual([]);
    expect(celular.galeria.opciones).toHaveLength(1);
    const { mediaTypes = 'images', allowsMultipleSelection = false } = celular.galeria.opciones[0]!;
    expect([mediaTypes].flat()).toEqual(['images']);
    expect(allowsMultipleSelection).toBe(false);
  });

  it('app.json: ni micrófono, ni ubicación, ni acceso a las fotos', () => {
    const { plugins, android } = ajustesDeLaApp.expo;
    const deEse = (nombre: string) =>
      plugins.find((p) => Array.isArray(p) && p[0] === nombre)?.[1] as unknown;
    const frase =
      'Mi Bodega usa la cámara para leer códigos de barras y tomar fotos de tus productos.';
    expect(deEse('expo-camera')).toEqual({
      cameraPermission: frase,
      microphonePermission: false,
      recordAudioAndroid: false,
    });
    expect(deEse('expo-image-picker')).toEqual({
      cameraPermission: frase,
      microphonePermission: false,
    });
    expect(JSON.stringify([plugins, android])).not.toMatch(/LOCATION|RECORD_AUDIO|READ_MEDIA/);
    expect(plugins.flat()).not.toContain('expo-media-library');
  });
});

describe('CA-18 · la cámara falla', () => {
  it('no enciende: lo dice, se puede probar de nuevo y elegir de la galería', async () => {
    await abrirNuevo(servidor);
    await irAFoto();
    await act(() => camara.actual?.onMountError?.({ message: 'Camera in use' }));
    await avanzar(300);
    expect(errores()).toEqual([T.camaraFalla]);
    await tocable(T.galeria);
    await tocar(T.probar);
    await avanzar(300);
    expect(errores()).toEqual([]);
    expect(camaraEncendida()).toBe(true);
  });

  it('no toma: lo dice, y se elige de la galería', async () => {
    tomadas.falla = true;
    await abrirNuevo(servidor);
    await irAFoto();
    await tocar(T.tomar);
    await avanzar(500);
    expect(errores()).toEqual([T.camaraFalla]);
    await tocar(T.galeria);
    await avanzar(500);
    expect(enLaCaja()).toBe(1);
  });
});

describe('CA-16 · si no se pudo, se dice en «Foto» y se elige otra', () => {
  it.each([
    ['no se abre', 'abrir', T.noSeAbre],
    ['no hay espacio', 'guardar', T.sinEspacio],
  ] as const)('%s', async (_, falla, texto) => {
    celular.achicador.falla = falla;
    const app = await abrirNuevo(servidor);
    await elegirUna();
    expect(app.getPathname()).toBe('/foto');
    expect(errores()).toEqual([texto]);
    expect(enDisco()).toEqual([]);
    celular.achicador.falla = null;
    await tocar(T.galeria);
    await avanzar(500);
    expect(app.getPathname()).toBe('/producto/nuevo');
    expect(enLaCaja()).toBe(2);
    expect(enDisco()).toHaveLength(1);
  });

  it('la galería no pudo entregarla', async () => {
    celular.galeria.falla = true;
    await abrirNuevo(servidor);
    await elegirUna();
    expect(errores()).toEqual([T.noSeAbre]);
  });
});
