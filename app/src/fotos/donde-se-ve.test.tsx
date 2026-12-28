// «Dónde se ve», fila por fila (spec 019: CA-19 y CA-22; contrato/valores.md; docs/diseno 02k, 03g,
// 09h y 10g). Las medidas son las del dibujo que la foto reemplaza.
import { act, screen } from 'expo-router/testing-library';
import { router } from 'expo-router';
import type { TestInstance } from 'test-renderer';

import { avanzar, conEspacioComun, escribir, prepararCelular, tocable } from '../acceso/tests/apoyo';
import { elMartes } from '../acceso/tests/resumen';
import { cerrarApp } from '../productos/tests/catalogo';
import {
  dibujosDe,
  reabrirSinInternet,
  tarjeta,
} from '../productos/tests/pantallas';
import { laPantalla, nombreLeido } from '../productos/tests/stock';
import {
  abrirInicio,
  agregar,
  boton,
  HOY,
  HUEVO,
  irAEscanear,
  escanear,
  pulsar,
  tarjetaVerde,
  vender,
} from '../ventas/tests/pantallas';
import { GASEOSA, irA, LECHE, PAPA_3, QUESO } from '../ventas/tests/ventas';
import {
  asentar,
  conFoto,
  delServidor,
  dentroDe,
  fotosALaVista,
  idDeFoto,
  imagenesDeFoto,
  ladoDe,
  laDelServidor,
  noSeAbre,
  rutaDeFoto,
} from './tests/apoyo';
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
/** Con foto: la leche (1), el huevo (2) y el queso (3). Sin foto: la gaseosa y la papa. */
let tienda: (typeof LECHE)[];
beforeEach(() => {
  jest.useFakeTimers();
  irA(HOY);
  servidor = prepararCelular();
  prepararModulos();
  servidor.resumen = elMartes();
  tienda = [
    conFoto(servidor, LECHE, 1),
    conFoto(servidor, HUEVO, 2),
    conFoto(servidor, QUESO, 3),
    GASEOSA,
    PAPA_3,
  ];
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const abrir = async () => {
  const app = await abrirInicio(servidor, tienda);
  await asentar();
  return app;
};
const enProductos = async () => {
  const app = await abrir();
  await pulsar('Productos');
  await asentar();
  return app;
};
/** Ahí se ve esa foto y ningún dibujo, en un cuadro de ese lado. */
function conSuFoto(donde: TestInstance, n: number, lado: number) {
  expect(fotosALaVista(donde)).toEqual([delServidor(n)]);
  expect(dibujosDe(donde)).toEqual([]);
  expect(ladoDe(imagenesDeFoto(donde)[0]!)).toEqual([lado, lado]);
}
function conSuDibujo(donde: TestInstance, dibujo: string) {
  expect(fotosALaVista(donde)).toEqual([]);
  expect(dibujosDe(donde)).toEqual([dibujo]);
}
const dicho = (e: TestInstance) => conEspacioComun(nombreLeido(e));

describe('CA-19 · se ve la foto, y sin ella el dibujo', () => {
  it('«Productos»: 56, y el lector no dice nada nuevo', async () => {
    await enProductos();
    conSuFoto(await tarjeta(LECHE.nombre), 1, 56);
    conSuFoto(await tarjeta(QUESO.nombre), 3, 56);
    conSuDibujo(await tarjeta(GASEOSA.nombre), 'gaseosa');
    expect(dicho(await tarjeta(LECHE.nombre))).toBe('Leche Gloria 400 g, Quedan 24, S/ 4.50');
  });

  it('«Inicio», los que no tienen código: 64', async () => {
    await abrir();
    const huevo = await boton(agregar('Huevo'));
    conSuFoto(huevo, 2, 64);
    expect(dicho(huevo)).toBe('Agregar Huevo, S/ 0.70');
  });

  it('«Inicio», al buscar: 56', async () => {
    await abrir();
    await escribir('Buscar por nombre o código', 'gloria');
    await avanzar(300);
    conSuFoto(await boton(agregar(LECHE.nombre)), 1, 56);
  });

  it('«Lo más vendido»: la foto de 44, y el dibujo también', async () => {
    await abrir();
    conSuFoto(await boton(/^Agregar Queso fresco/), 3, 44);
    conSuFoto(await boton(/^Agregar Leche Gloria 400 g/), 1, 44);
    const papa = await boton(/^Agregar Papa amarilla/);
    conSuDibujo(papa, 'papa');
    expect(ladoDe(dentroDe(papa).find((e) => e.type === 'Image')!)).toEqual([44, 44]);
  });

  it('«Escanear»: 56 en la tarjeta; en «En esta venta» sigue el dibujo', async () => {
    await abrir();
    await irAEscanear();
    await escanear(LECHE);
    await asentar();
    conSuFoto(await boton(tarjetaVerde(LECHE.nombre)), 1, 56);
    conSuDibujo(await boton(/^Leche Gloria 400 g, 1 ×/), 'leche');
    expect(fotosALaVista()).toEqual([delServidor(1)]);
    await escanear(GASEOSA);
    conSuDibujo(await boton(tarjetaVerde(GASEOSA.nombre)), 'gaseosa');
  });

  it('«Detalle»: 196 y sin hojas; sin foto, el dibujo de siempre', async () => {
    await enProductos();
    await pulsar(/^Leche Gloria 400 g/);
    await asentar();
    conSuFoto(laPantalla(), 1, 196);
    await pulsar('Volver');
    await pulsar(/^Gaseosa 500 ml/);
    expect(fotosALaVista()).toEqual([]);
    expect(dibujosDe(laPantalla()).sort()).toEqual(['gaseosa', 'hoja', 'hoja']);
  });

  it('el formulario: 104', async () => {
    await enProductos();
    await pulsar(/^Leche Gloria 400 g/);
    await pulsar('Editar producto');
    await asentar();
    conSuFoto(laPantalla(), 1, 104);
  });
});

describe('CA-19 · sigue el dibujo', () => {
  it.each([
    ['Venta actual', '/venta', ['huevo', 'leche']],
    ['Llegó mercadería', `/llegada/${LECHE.id}`, null],
    ['Corregir', `/corregir/${LECHE.id}`, null],
    ['Avisos', '/avisos', ['leche']],
    ['Resumen', '/resumen', null],
    ['Etiquetas', '/etiquetas', ['huevo']],
  ])('en «%s»', async (_, ruta, dibujos) => {
    // Por acabarse, para que esté en «Avisos».
    tienda[0] = { ...tienda[0]!, minimo: 30 };
    await enProductos();
    // La foto está en el celular y se ve en la fila; en la otra pantalla, no.
    expect(fotosALaVista(await tarjeta(LECHE.nombre))).toEqual([delServidor(1)]);
    await vender([tienda[0], 1], [tienda[1]!, 1]);
    await act(() => router.push(ruta));
    await asentar();
    expect(fotosALaVista()).toEqual([]);
    if (dibujos) expect(dibujosDe(laPantalla())).toEqual(expect.arrayContaining(dibujos));
  });
});

describe('CA-19 y CA-20 · mientras llega', () => {
  it('va el dibujo, sin aviso ni hueco, y la foto entra sola', async () => {
    tienda = [tienda[0]!];
    const soltar = servidor.retener('ver_foto');
    servidor.resumen = null;
    await enProductos();
    conSuDibujo(await tarjeta(LECHE.nombre), 'leche');
    expect(screen.queryByText(/foto/i)).toBeNull();
    soltar('normal');
    await asentar();
    conSuFoto(await tarjeta(LECHE.nombre), 1, 56);
  });

  it('la que pone otro celular aparece sola en menos de un minuto', async () => {
    await enProductos();
    servidor.otroCelularPoneFoto(GASEOSA.id, idDeFoto(7), laDelServidor(7));
    await avanzar(59_000);
    conSuFoto(await tarjeta(GASEOSA.nombre), 7, 56);
  });

  it('al reabrir sin internet siguen las ya vistas', async () => {
    await enProductos();
    const pedidas = servidor.fotosPedidas().length;
    await reabrirSinInternet(servidor);
    await asentar();
    conSuFoto(await tarjeta(LECHE.nombre), 1, 56);
    conSuFoto(await tarjeta(QUESO.nombre), 3, 56);
    expect(servidor.fotosPedidas()).toHaveLength(pedidas);
  });
});

describe('CA-22 · la foto que no se puede ver', () => {
  it('si el archivo no se abre, el dibujo, y se baja otra vez', async () => {
    tienda = [tienda[0]!];
    servidor.resumen = null;
    await enProductos();
    expect(servidor.fotosPedidas()).toEqual([idDeFoto(1)]);
    const soltar = servidor.retener('ver_foto');
    celular.disco.set(rutaDeFoto(1), new Uint8Array([0xff, 0xd8, 0xff]));
    await noSeAbre(imagenesDeFoto(await tarjeta(LECHE.nombre))[0]!);
    conSuDibujo(await tarjeta(LECHE.nombre), 'leche');
    expect(servidor.fotosPedidas()).toEqual([idDeFoto(1), idDeFoto(1)]);
    soltar('normal');
    await asentar();
    conSuFoto(await tarjeta(LECHE.nombre), 1, 56);
  });

  it('con 404, el dibujo en «Productos» y en «Detalle», y se pide una vez', async () => {
    tienda = [tienda[0]!];
    servidor.resumen = null;
    servidor.fotos.clear();
    await enProductos();
    conSuDibujo(await tarjeta(LECHE.nombre), 'leche');
    await avanzar(120_000);
    await pulsar(/^Leche Gloria 400 g/);
    await asentar();
    expect(fotosALaVista()).toEqual([]);
    expect(dibujosDe(laPantalla())).toContain('leche');
    expect(servidor.fotosPedidas()).toEqual([idDeFoto(1)]);
    expect(enDisco()).toEqual([]);
    await tocable('Editar producto');
  });
});
