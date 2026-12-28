// CA-20 y CA-13 vistos desde «Productos» (spec 019): con 3 000 productos con foto, bajar rápido hasta
// el final no pide las de en medio, y la que llega repinta solo su fila.
import { fireEvent, screen } from 'expo-router/testing-library';
import type { TestInstance } from 'test-renderer';

import { avanzar, guardarSesion, abrirApp, irALaLista, prepararCelular } from '../acceso/tests/apoyo';
import { cerrarApp } from '../productos/tests/catalogo';
import { productos } from '../productos/tests/datos';
import type * as Ilustraciones from '../productos/Ilustracion';
import { asentar, conFoto, fotosALaVista, idDeFoto } from './tests/apoyo';
import { prepararModulos } from './tests/modulos';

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
/** Cuántas veces se pintó el dibujo de cada producto. */
const mockPintados: string[] = [];
jest.mock('../productos/Ilustracion', () => {
  const { Ilustracion } = jest.requireActual<typeof Ilustraciones>('../productos/Ilustracion');
  return {
    Ilustracion: (props: Parameters<typeof Ilustracion>[0]) => {
      mockPintados.push(String(props.nombre));
      return Ilustracion(props);
    },
  };
});

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  servidor = prepararCelular();
  prepararModulos();
  servidor.porPagina = 3000;
});
afterEach(async () => {
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.restoreAllMocks();
});

/** Los números de los productos dibujados, en orden. */
const dibujados = () =>
  screen
    .queryAllByText(/^Producto inventado \d{4}$/)
    .map((e) => Number(String(e.props.children).slice(-4)));
const pedidas = () => servidor.fotosPedidas().map((id) => Number(id.slice(-12)));

async function abrirProductos(cuantos: number) {
  servidor.productos = productos(cuantos).map((p, i) => conFoto(servidor, p, i + 1));
  guardarSesion();
  await abrirApp();
  await irALaLista();
  await screen.findByText('Producto inventado 0001');
}

function laLista(): TestInstance {
  let e = screen.getByText('Producto inventado 0001');
  while (e.type !== 'RCTScrollView') e = e.parent!;
  return e;
}

it('CA-20 · con 3 000, bajar rápido hasta el final no pide las de en medio', async () => {
  const soltar = [servidor.retener('ver_foto'), servidor.retener('ver_foto')];
  await abrirProductos(3000);
  await asentar();
  const primeras = pedidas();
  expect(primeras).toHaveLength(2);

  const ALTO = 3000 * 87;
  const lista = laLista();
  await fireEvent(lista, 'layout', {
    nativeEvent: { layout: { x: 0, y: 0, width: 390, height: 640 } },
  });
  await fireEvent(lista, 'contentSizeChange', 390, ALTO);
  // De golpe y a saltos, como quien desliza con fuerza.
  for (let vuelta = 0; vuelta < 400 && !dibujados().includes(3000); vuelta += 1) {
    await fireEvent.scroll(lista, {
      nativeEvent: {
        contentOffset: { x: 0, y: Math.min(ALTO - 640, (vuelta + 1) * 26_000) },
        contentSize: { width: 390, height: ALTO },
        layoutMeasurement: { width: 390, height: 640 },
      },
    });
    await avanzar(100);
  }
  expect(dibujados()).toContain(3000);
  expect(pedidas()).toEqual(primeras);

  soltar.forEach((hacer) => hacer('normal'));
  for (let i = 0; i < 20; i += 1) await asentar();
  const quedan = new Set(dibujados());
  expect(quedan.size).toBeLessThan(200);
  // Las dos que ya iban y, de las demás, solo de filas que siguen ahí.
  expect(pedidas().slice(2).filter((n) => !quedan.has(n))).toEqual([]);
  expect(pedidas()).toContain(3000);
  expect(new Set(pedidas()).size).toBe(pedidas().length);
});

it('CA-20 · la foto que llega repinta solo su fila', async () => {
  const soltar = Array.from({ length: 5 }, () => servidor.retener('ver_foto'));
  await abrirProductos(5);
  await asentar();
  expect(fotosALaVista()).toEqual([]);
  const [primera, segunda] = pedidas();
  mockPintados.length = 0;
  soltar[0]!('normal');
  await asentar();
  expect(servidor.fotosPedidas()[0]).toBe(idDeFoto(primera!));
  expect(fotosALaVista()).toEqual([`del servidor ${primera}`]);
  const suyo = `Producto inventado ${String(primera).padStart(4, '0')}`;
  expect(mockPintados.filter((nombre) => nombre !== suyo)).toEqual([]);
  soltar[1]!('normal');
  await asentar();
  expect(fotosALaVista().sort()).toEqual(
    [primera, segunda].map((n) => `del servidor ${n}`).sort(),
  );
});
