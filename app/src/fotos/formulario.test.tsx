// La caja de la foto en «Producto nuevo» y «Editar» (spec 019, CA-15 y CA-17; contrato/valores.md,
// «Poner y quitar» y «Textos en la app»). El servidor simulado cumple esa tabla.
import { fireEvent, screen } from 'expo-router/testing-library';
import { ScrollView } from 'react-native';

import {
  almacen,
  avanzar,
  avisos,
  error,
  escribir,
  escrito,
  MENSAJE,
  prepararCelular,
  type Respuesta,
  tocable,
  tocar,
} from '../acceso/tests/apoyo';
import { cerrarApp } from '../productos/tests/catalogo';
import { GLORIA } from '../productos/tests/datos';
import {
  abrirEdicion,
  abrirNuevo,
  dibujosALaVista,
  elegida,
  elegir,
  reabrirSinInternet,
  TEXTO,
} from '../productos/tests/pantallas';
import { enfocar } from '../tests/expo-camera';
import {
  conFoto,
  delServidor,
  deSobra,
  elegirUna,
  enLaCaja,
  fotosALaVista,
  guardar,
  idDeFoto,
  laDelServidor,
  rutaDeFoto,
  T,
  tomarUna,
  volver,
} from './tests/apoyo';
import { enDisco, laHecha, prepararModulos } from './tests/modulos';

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
  servidor = prepararCelular();
  prepararModulos();
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.restoreAllMocks();
});

const PRECIO = 'Precio de venta';

/** Huevo suelto a S/ 0.70, 30 unidades: todo lo que se escribe antes de la foto. */
async function llenar() {
  await escribir('Nombre', 'Huevo suelto');
  await escribir(PRECIO, '0.70');
  await escribir('Te costó', '0.55');
  await escribir('¿Cuántos tienes ahora?', '30');
}
async function sigueLoEscrito() {
  expect(await escrito('Nombre')).toBe('Huevo suelto');
  expect(await escrito(PRECIO)).toBe('0.70');
  expect(await escrito('Te costó')).toBe('0.55');
  expect(await escrito('¿Cuántos tienes ahora?')).toBe('30');
}
/** El producto que se creó, y ninguno repetido. */
function elNuevo() {
  const nuevos = (servidor.productos as (typeof GLORIA)[]).filter((p) => p.id !== GLORIA.id);
  expect(nuevos).toHaveLength(1);
  return nuevos[0]!;
}
/** Qué foto tiene ese producto en el servidor: el número de la que se eligió. */
const fotoDe = ({ id }: { id: string }) => {
  const { foto } = servidor.producto(id);
  return foto ? (laHecha(servidor.fotos.get(foto))?.n ?? null) : null;
};
const rutasDeFoto = () => [...servidor.de('poner_foto'), ...servidor.de('quitar_foto')];

describe('CA-15 · en «Producto nuevo»', () => {
  it.each([
    ['tomada', tomarUna, 101],
    ['elegida', elegirUna, 1],
  ])('la %s vuelve al formulario, lo escrito sigue, y vale al guardar', async (_, traer, n) => {
    const app = await abrirNuevo(servidor, [GLORIA]);
    await llenar();
    expect(enLaCaja()).toBeNull();
    await traer();
    expect(app.getPathname()).toBe('/producto/nuevo');
    await sigueLoEscrito();
    expect(enLaCaja()).toBe(n);
    expect(screen.queryByRole('button', { name: T.tomarOpcional })).toBeNull();
    await tocable(T.cambiar);
    await tocable(T.quitar);
    // Hasta guardar no sale nada del celular.
    expect(rutasDeFoto()).toEqual([]);

    await guardar();
    expect(await screen.findByText(TEXTO.guardado)).toBeOnTheScreen();
    const nuevo = elNuevo();
    expect(app.getPathname()).toBe(`/producto/${nuevo.id}`);
    expect(fotoDe(nuevo)).toBe(n);
    expect(servidor.fotosPuestas()).toEqual([[nuevo.foto, null]]);
    // Se ve al momento, sin bajarla, y no queda otra copia.
    expect(fotosALaVista()).toEqual([n]);
    expect(servidor.fotosPedidas()).toEqual([]);
    expect(enDisco()).toHaveLength(1);
    expect(deSobra()).toEqual([]);
  });

  it('sin foto se guarda como siempre', async () => {
    await abrirNuevo(servidor, [GLORIA]);
    await tocable(T.tomarOpcional);
    await llenar();
    await guardar();
    expect(await screen.findByText(TEXTO.guardado)).toBeOnTheScreen();
    expect(elNuevo().foto).toBeUndefined();
    expect(rutasDeFoto()).toEqual([]);
  });

  it('«Cambiar foto»: queda la segunda, y de la primera no queda nada', async () => {
    await abrirNuevo(servidor, [GLORIA]);
    await llenar();
    await elegirUna();
    const [primera] = enDisco();
    await tomarUna(T.cambiar);
    expect(enLaCaja()).toBe(101);
    expect(enDisco()).toHaveLength(1);
    expect(enDisco()).not.toContain(primera);
    await guardar();
    expect(fotoDe(elNuevo())).toBe(101);
    expect(servidor.de('poner_foto')).toHaveLength(1);
  });

  it('«Quitar foto»: vuelve a «Tomar foto (opcional)» y no se envía ninguna', async () => {
    await abrirNuevo(servidor, [GLORIA]);
    await llenar();
    await elegirUna();
    await tocar(T.quitar);
    expect(enLaCaja()).toBeNull();
    await tocable(T.tomarOpcional);
    await sigueLoEscrito();
    expect(enDisco()).toEqual([]);
    await guardar();
    expect(await screen.findByText(TEXTO.guardado)).toBeOnTheScreen();
    expect(elNuevo().foto).toBeUndefined();
    expect(rutasDeFoto()).toEqual([]);
  });

  it('salir sin guardar no deja la elegida en el celular', async () => {
    const app = await abrirNuevo(servidor, [GLORIA]);
    await llenar();
    await elegirUna();
    expect(enDisco()).toHaveLength(1);
    await volver();
    expect(app.getPathname()).toBe('/productos');
    expect(enDisco()).toEqual([]);
    expect(servidor.productos).toEqual([GLORIA]);
  });

  it('leer el código con la cámara no pierde la foto, ni «Por kilo»', async () => {
    await abrirNuevo(servidor, [GLORIA]);
    await elegirUna();
    await elegir('Por kilo');
    await tocar('Escanear código');
    await tocable('Escribir el número');
    await enfocar('7750182002837');
    await avanzar(500);
    expect(await escrito('Código de barras')).toBe('7750182002837');
    expect(enLaCaja()).toBe(1);
    expect(await elegida('Por kilo')).toBe(true);
  });
});

describe('CA-15 · en «Editar»', () => {
  const X = idDeFoto(1);
  let CON_X: typeof GLORIA;
  beforeEach(() => {
    CON_X = conFoto(servidor, GLORIA, 1);
  });

  it('muestra la que tiene, y «Cambiar foto» vale al guardar', async () => {
    await abrirEdicion(servidor, CON_X);
    await avanzar(500);
    expect(enLaCaja()).toBe(delServidor(1));
    await elegirUna(T.cambiar);
    expect(enLaCaja()).toBe(1);
    expect(rutasDeFoto()).toEqual([]);
    expect(servidor.producto(GLORIA.id).foto).toBe(X);
    await guardar();
    expect(await screen.findByText(TEXTO.guardado)).toBeOnTheScreen();
    expect(servidor.fotosPuestas()).toEqual([[servidor.producto(GLORIA.id).foto, X]]);
    expect(fotoDe(GLORIA)).toBe(1);
    expect(fotosALaVista()).toEqual([1]);
    expect(servidor.fotosPedidas()).toEqual([X]);
    expect(deSobra()).toEqual([]);
  });

  it('«Quitar foto» vale al guardar', async () => {
    await abrirEdicion(servidor, CON_X);
    await avanzar(500);
    await tocar(T.quitar);
    expect(enLaCaja()).toBeNull();
    await tocable(T.tomarOpcional);
    expect(rutasDeFoto()).toEqual([]);
    expect(servidor.producto(GLORIA.id).foto).toBe(X);
    await guardar();
    expect(await screen.findByText(TEXTO.guardado)).toBeOnTheScreen();
    expect(servidor.de('quitar_foto').map((p) => p.ruta)).toEqual([
      `/v1/productos/${GLORIA.id}/foto/${X}`,
    ]);
    expect(servidor.producto(GLORIA.id).foto).toBeUndefined();
    expect(fotosALaVista()).toEqual([]);
    expect(dibujosALaVista()).toContain('leche');
  });

  it.each([
    ['cambiarla', () => elegirUna(T.cambiar)],
    ['quitarla', () => tocar(T.quitar)],
  ])('salir sin guardar después de %s deja la de antes', async (_, hacer) => {
    await abrirEdicion(servidor, CON_X);
    await avanzar(500);
    await hacer();
    await volver();
    expect(fotosALaVista()).toEqual([delServidor(1)]);
    expect(rutasDeFoto()).toEqual([]);
    expect(enDisco()).toEqual([rutaDeFoto(1)]);
  });

  it('guardar otro dato no toca la foto', async () => {
    await abrirEdicion(servidor, CON_X);
    await tocable(T.cambiar);
    await escribir(PRECIO, '4.80');
    await guardar();
    expect(servidor.producto(GLORIA.id)).toMatchObject({ precio: 480, foto: X });
    expect(rutasDeFoto()).toEqual([]);
  });

  it('sin que haya llegado, va el dibujo, y se puede quitar', async () => {
    servidor.fotos.clear();
    await abrirEdicion(servidor, CON_X);
    await avanzar(500);
    expect(fotosALaVista()).toEqual([]);
    expect(dibujosALaVista()).toEqual(['leche']);
    await tocable(T.cambiar);
    await tocar(T.quitar);
    await guardar();
    expect(servidor.producto(GLORIA.id).foto).toBeUndefined();
  });

  it('RF-050 · sin internet se elige, y el formulario dice que guardar lo necesita', async () => {
    await abrirNuevo(servidor, [GLORIA]);
    await volver();
    await reabrirSinInternet(servidor);
    await tocar('Producto nuevo');
    await llenar();
    await elegirUna();
    expect(enLaCaja()).toBe(1);
    expect(screen.getByText(TEXTO.necesitaInternet)).toBeOnTheScreen();
    await fireEvent.press(screen.getByRole('button', { name: 'Guardar producto' }));
    await avanzar(500);
    expect(rutasDeFoto()).toEqual([]);
  });
});

describe('CA-17 · el producto entra y la foto no', () => {
  it.each<[string, Respuesta, string]>([
    ['sin señal', 'sin_conexion', T.faltaLaFoto],
    ['la respuesta se pierde', 'se_pierde', T.faltaLaFoto],
    ['un servidor anterior (CA-23)', { status: 404 }, T.faltaLaFoto],
    [
      'no disponible',
      error(503, 'no_disponible', MENSAJE.noDisponible),
      T.faltaPorque(MENSAJE.noDisponible),
    ],
    [
      'sin lugar',
      error(503, 'sin_lugar_para_fotos', MENSAJE.sinLugarParaFotos),
      T.faltaPorque(MENSAJE.sinLugarParaFotos),
    ],
    [
      'no la acepta',
      error(422, 'foto_invalida', MENSAJE.fotoInvalida),
      T.faltaPorque(MENSAJE.fotoInvalida),
    ],
  ])('%s: lo dice, y el mismo botón envía lo que falta', async (_, respuesta, texto) => {
    const app = await abrirNuevo(servidor, [GLORIA]);
    await llenar();
    await elegirUna();
    servidor.responder('poner_foto', respuesta);
    await guardar();
    expect(app.getPathname()).toBe('/producto/nuevo');
    expect(avisos()).toEqual([texto]);
    expect(enLaCaja()).toBe(1);
    const nuevo = elNuevo();

    await guardar();
    expect(await screen.findByText(TEXTO.guardado)).toBeOnTheScreen();
    expect(app.getPathname()).toBe(`/producto/${nuevo.id}`);
    // Un producto, con su stock contado una vez, y una foto.
    expect(elNuevo()).toMatchObject({ id: nuevo.id, nombre: 'Huevo suelto', stock: 30, edicion: 1 });
    expect(fotoDe(nuevo)).toBe(1);
    expect([...servidor.fotos.keys()]).toEqual([elNuevo().foto]);
    // Las dos veces con el mismo identificador.
    const puestas = servidor.fotosPuestas();
    expect(puestas).toHaveLength(2);
    expect(puestas[0]).toEqual(puestas[1]);
    expect(deSobra()).toEqual([]);
  });

  it('con el tope de fotos lo dice el servidor; al quitarla se guarda sin foto', async () => {
    servidor.topeDeFotos = 0;
    await abrirNuevo(servidor, [GLORIA]);
    await llenar();
    await elegirUna();
    await guardar();
    expect(avisos()).toEqual([T.faltaPorque(MENSAJE.topeDeFotos)]);
    await tocar(T.quitar);
    await guardar();
    expect(await screen.findByText(TEXTO.guardado)).toBeOnTheScreen();
    expect(elNuevo().foto).toBeUndefined();
    expect(enDisco()).toEqual([]);
  });

  it('si lo que falla es el producto, la foto espera', async () => {
    await abrirNuevo(servidor, [GLORIA]);
    await llenar();
    await elegirUna();
    servidor.responder('guardar_producto_dueno', 'sin_conexion');
    await guardar();
    expect(avisos()).toEqual([TEXTO.sinRespuesta]);
    expect(rutasDeFoto()).toEqual([]);
    expect(enLaCaja()).toBe(1);
    await guardar();
    expect(fotoDe(elNuevo())).toBe(1);
  });

  it('lo que se corrige después de fallar la foto también se guarda', async () => {
    await abrirNuevo(servidor, [GLORIA]);
    await llenar();
    await elegirUna();
    servidor.responder('poner_foto', 'sin_conexion');
    await guardar();
    await escribir(PRECIO, '0.80');
    await guardar();
    expect(await screen.findByText(TEXTO.guardado)).toBeOnTheScreen();
    expect(elNuevo()).toMatchObject({ precio: 80, stock: 30 });
    expect(fotoDe(elNuevo())).toBe(1);
  });

  it('quien se va sin reintentar tiene su producto, y la foto no queda en el celular', async () => {
    await abrirNuevo(servidor, [GLORIA]);
    await llenar();
    await elegirUna();
    servidor.responder('poner_foto', 'sin_conexion');
    await guardar();
    await volver();
    expect(await screen.findByText('Huevo suelto')).toBeOnTheScreen();
    expect(enDisco()).toEqual([]);
  });

  it('dos toques seguidos son un solo envío', async () => {
    await abrirNuevo(servidor, [GLORIA]);
    await llenar();
    await elegirUna();
    const soltar = servidor.retener('poner_foto');
    const boton = await tocable('Guardar producto');
    await fireEvent.press(boton);
    await avanzar(300);
    await fireEvent.press(boton);
    await avanzar(300);
    expect(servidor.de('poner_foto')).toHaveLength(1);
    soltar('normal');
    await avanzar(500);
    expect(await screen.findByText(TEXTO.guardado)).toBeOnTheScreen();
    expect(servidor.de('poner_foto')).toHaveLength(1);
  });
});

describe('CA-17 · otro celular la cambió mientras tanto', () => {
  it('`foto_cambiada`: lo dice, la caja sigue con la elegida y el segundo toque deja la suya', async () => {
    await abrirEdicion(servidor, conFoto(servidor, GLORIA, 1));
    await elegirUna(T.cambiar);
    servidor.otroCelularPoneFoto(GLORIA.id, idDeFoto(2), laDelServidor(2));
    await guardar();
    expect(avisos()).toEqual([T.faltaPorque(MENSAJE.fotoCambiada)]);
    expect(enLaCaja()).toBe(1);
    expect(servidor.producto(GLORIA.id).foto).toBe(idDeFoto(2));
    await guardar();
    expect(await screen.findByText(TEXTO.guardado)).toBeOnTheScreen();
    expect(fotoDe(GLORIA)).toBe(1);
    const { foto } = servidor.producto(GLORIA.id);
    expect(servidor.fotosPuestas()).toEqual([
      [foto, idDeFoto(1)],
      [foto, idDeFoto(2)],
    ]);
    expect(fotosALaVista()).toEqual([1]);
  });

  it('al quitar: dice que ya es otra y la muestra; no se quita sin verla', async () => {
    await abrirEdicion(servidor, conFoto(servidor, GLORIA, 1));
    await tocar(T.quitar);
    servidor.otroCelularPoneFoto(GLORIA.id, idDeFoto(2), laDelServidor(2));
    await guardar();
    const [aviso, ...mas] = avisos();
    expect(mas).toEqual([]);
    expect(aviso).toContain(MENSAJE.fotoCambiadaAlQuitar);
    await avanzar(500);
    expect(enLaCaja()).toBe(delServidor(2));
    expect(servidor.producto(GLORIA.id).foto).toBe(idDeFoto(2));
  });
});

it.each<[string, Respuesta]>([
  ['sin señal', 'sin_conexion'],
  ['la respuesta se pierde', 'se_pierde'],
])('CA-17 · no se pudo quitar (%s): lo dice, y el mismo botón la quita', async (_, respuesta) => {
  await abrirEdicion(servidor, conFoto(servidor, GLORIA, 1));
  await tocar(T.quitar);
  servidor.responder('quitar_foto', respuesta);
  await guardar();
  expect(avisos()).toEqual([T.noSeQuito]);
  await guardar();
  expect(await screen.findByText(TEXTO.guardado)).toBeOnTheScreen();
  expect(servidor.producto(GLORIA.id).foto).toBeUndefined();
});

it('CA-21 · si la sesión se cierra al enviar la foto, va a «Ingreso» y no queda ninguna', async () => {
  const app = await abrirNuevo(servidor, [GLORIA]);
  await llenar();
  await elegirUna();
  servidor.responder('poner_foto', error(401, 'sesion_cerrada', MENSAJE.sesionCerrada));
  await guardar();
  expect(app.getPathname()).toBe('/ingreso');
  expect(almacen.has('sesion')).toBe(false);
  expect(enDisco()).toEqual([]);
});

describe('019, C2 · el aviso que habla de la foto', () => {
  /** Cada vez que la pantalla subió sola, y hasta dónde. Se llama antes de abrir la app. */
  function subidas() {
    const espia = jest.spyOn(ScrollView.prototype, 'scrollTo').mockImplementation(() => {});
    espia.mockClear();
    return () => espia.mock.calls.map(([a]) => a);
  }
  const otroLaCambia = (n: number) =>
    servidor.otroCelularPoneFoto(GLORIA.id, idDeFoto(n), laDelServidor(n));

  it('«…su foto es esta» sube el formulario hasta la foto, una sola vez', async () => {
    const subio = subidas();
    await abrirEdicion(servidor, conFoto(servidor, GLORIA, 1));
    await elegirUna(T.cambiar);
    otroLaCambia(2);
    await guardar();
    // La suya entra sin que la app lo sepa, y la descarta.
    servidor.responder('poner_foto', 'se_pierde');
    await guardar();
    await tocar(T.quitar);
    expect(subio()).toEqual([]);
    await guardar();
    expect(avisos()).toEqual([
      'Tu producto ya está guardado, pero su foto es esta. Si no la quieres, toca «Quitar foto» y guarda otra vez.',
    ]);
    expect(enLaCaja()).toBe(1);
    expect(subio()).toEqual([{ y: 0 }]);
    await escribir(PRECIO, '4.80');
    expect(subio()).toHaveLength(1);
  });

  it.each<[string, () => Promise<unknown> | void, string]>([
    ['la foto no entró', () => servidor.responder('poner_foto', 'sin_conexion'), T.faltaLaFoto],
    [
      'el servidor no la acepta',
      () => servidor.responder('poner_foto', error(422, 'foto_invalida', MENSAJE.fotoInvalida)),
      T.faltaPorque(MENSAJE.fotoInvalida),
    ],
    ['otro celular la cambió', () => void otroLaCambia(2), T.faltaPorque(MENSAJE.fotoCambiada)],
    [
      'el producto no entró',
      () => servidor.responder('guardar_producto_dueno', 'sin_conexion'),
      TEXTO.sinRespuesta,
    ],
    ['falta el precio', () => escribir(PRECIO, ''), 'Escribe el precio.'],
  ])('%s: ese aviso no lo sube', async (_, pasar, texto) => {
    const subio = subidas();
    await abrirEdicion(servidor, conFoto(servidor, GLORIA, 1));
    await elegirUna(T.cambiar);
    await pasar();
    await guardar();
    expect(avisos()).toEqual([texto]);
    expect(subio()).toEqual([]);
  });

  it.each<[string, () => void, string]>([
    ['no se pudo quitar', () => servidor.responder('quitar_foto', 'sin_conexion'), T.noSeQuito],
    ['la que iba a quitar ya es otra', () => void otroLaCambia(2), MENSAJE.fotoCambiadaAlQuitar],
  ])('%s: ese aviso no lo sube', async (_, pasar, texto) => {
    const subio = subidas();
    await abrirEdicion(servidor, conFoto(servidor, GLORIA, 1));
    await tocar(T.quitar);
    pasar();
    await guardar();
    expect(avisos()).toEqual([texto]);
    expect(subio()).toEqual([]);
  });
});
