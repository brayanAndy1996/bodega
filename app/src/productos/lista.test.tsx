// 09b Productos y la barra de abajo (spec 004): CA-11 (tarjetas), CA-12, CA-13 en pantalla y
// CA-20 (dibujos y botones). Textos: plan.md, «Pantallas».
import { fireEvent, screen } from 'expo-router/testing-library';

import {
  abrirApp,
  avanzar,
  campo,
  escribir,
  escrito,
  guardarSesion,
  MENSAJE,
  prepararCelular,
  tocable,
  tocar,
  volverDelFondo,
  irALaLista,
} from '../acceso/tests/apoyo';
import { enfocar } from '../tests/expo-camera';
import { cerrarApp } from './tests/catalogo';
import { CAFE, DE_LA_TABLA, FRANCES, GLORIA, PINA, productos, unProducto } from './tests/datos';
import {
  abrirLista,
  camaraEncendida,
  dibujosDe,
  reabrirSinInternet,
  tarjeta,
  tarjetas,
  TEXTO,
  tarjetaVerde,
} from './tests/pantallas';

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
  expect(servidor.violaciones).toEqual([]);
  jest.restoreAllMocks();
});

const BUSCAR = 'Buscar por nombre o código';
const NOMBRES = DE_LA_TABLA.map((p) => p.nombre);
/** Los nombres de la tabla que se ven, en el orden en que se ven. */
const nombresALaVista = () =>
  screen
    .queryAllByText(new RegExp(`^(${NOMBRES.join('|')})$`))
    .map((e) => e.children.filter((h) => typeof h === 'string').join(''));

describe('CA-20 · la lista', () => {
  // Desde la 005 el stock reemplaza a «Por unidad» y «Por kilo»; en kilos se sigue distinguiendo.
  it('cada tarjeta se lee con nombre, stock y precio', async () => {
    await abrirLista(servidor, [
      { ...GLORIA, stock: 24, contado: true },
      unProducto(9, {
        nombre: 'PAPAS amarillas',
        se_vende_por: 'kilo',
        precio: 350,
        stock: 2500,
        contado: true,
      }),
    ]);
    expect(await tarjeta(GLORIA.nombre)).toHaveTextContent(/Quedan 24.*S\/ 4\.50/);
    expect(await tarjeta('PAPAS amarillas')).toHaveTextContent(/Quedan 2\.5 kg.*S\/ 3\.50/);
    // El lector de pantalla también oye el precio.
    const name = /Leche Gloria 400 g.*S\/ 4\.50/;
    expect(
      screen.queryAllByRole('button', { name }).length +
        screen.queryAllByRole('link', { name }).length,
    ).toBe(1);
  });

  it.each([
    ['Leche Gloria 400 g', 'leche'],
    ['Pan francés', 'baguette'],
    ['Panes de yema', 'baguette'],
    ['Coca-Cola 500 ml', 'gaseosa'],
    ['Salsa de tomate', 'lata'],
    ['PAPAS amarillas', 'papa'],
    ['Arroz Costeño 1 kg', 'arroz'],
    ['Papaya', 'canasta'],
    ['Vela misionera', 'canasta'],
  ])('la tarjeta de «%s» lleva el dibujo «%s»', async (nombre, dibujo) => {
    await abrirLista(servidor, [unProducto(1, { nombre })]);
    expect(dibujosDe(await tarjeta(nombre))).toEqual([dibujo]);
  });

  it('las tarjetas salen por nombre sin tildes, como al buscar', async () => {
    await abrirLista(servidor, DE_LA_TABLA);
    expect(nombresALaVista()).toEqual([CAFE, GLORIA, FRANCES, PINA].map((p) => p.nombre));
  });

  it('al tocar una tarjeta se abre ese producto', async () => {
    const app = await abrirLista(servidor);
    await fireEvent.press(await tarjeta(PINA.nombre));
    await tocable('Editar producto');
    expect(app.getPathname()).toBe(`/producto/${PINA.id}`);
    expect(screen.getByText(PINA.nombre)).toBeOnTheScreen();
    expect(screen.queryByText(GLORIA.nombre)).toBeNull();
  });

  it('«Producto nuevo» abre el formulario', async () => {
    const app = await abrirLista(servidor);
    await tocar('Producto nuevo');
    await campo('Código de barras');
    expect(app.getPathname()).toBe('/producto/nuevo');
  });

  it('vacía: lo dice y «Agregar producto» abre el formulario', async () => {
    const app = await abrirLista(servidor, []);
    expect(screen.getByText(TEXTO.vaciaDetalle)).toBeOnTheScreen();
    expect(screen.queryByText(TEXTO.sinResultados)).toBeNull();
    await tocar('Agregar producto');
    await campo('Código de barras');
    expect(app.getPathname()).toBe('/producto/nuevo');
  });

  it('con productos no dice que está vacía ni ofrece «Agregar producto»', async () => {
    await abrirLista(servidor);
    expect(screen.queryByText(TEXTO.vacia)).toBeNull();
    expect(screen.queryByRole('button', { name: 'Agregar producto' })).toBeNull();
    expect(screen.queryByText(TEXTO.algunaNotaSinInternet)).toBeNull();
    expect(screen.queryByText(TEXTO.bajando)).toBeNull();
  });
});

describe('CA-11 · buscar en la lista', () => {
  it.each<[string, (typeof GLORIA)[]]>([
    ['', [CAFE, GLORIA, FRANCES, PINA]],
    ['leche', [GLORIA]],
    ['GLO lec', [GLORIA]],
    ['1975', [GLORIA]],
    ['775 1271 021975', [GLORIA]],
    ['pina', [PINA]],
    ['036000291452', [PINA]],
    ['CAFÉ', [CAFE]],
  ])('escribir «%s» deja las tarjetas de la tabla', async (texto, salen) => {
    await abrirLista(servidor);
    await escribir(BUSCAR, texto);
    await avanzar(500);
    expect(nombresALaVista()).toEqual(salen.map((p) => p.nombre));
    expect(screen.queryByText(TEXTO.sinResultados)).toBeNull();
  });

  it.each(['197', 'xyz'])('con «%s» dice que no hay, y al borrar vuelven todos', async (texto) => {
    await abrirLista(servidor);
    await escribir(BUSCAR, texto);
    expect(await screen.findByText(TEXTO.sinResultados)).toBeOnTheScreen();
    expect(screen.getByText(TEXTO.sinResultadosDetalle)).toBeOnTheScreen();
    expect(screen.queryByText(TEXTO.vacia)).toBeNull();
    expect(nombresALaVista()).toEqual([]);
    await escribir(BUSCAR, '');
    await screen.findByText(GLORIA.nombre);
    expect(nombresALaVista()).toHaveLength(4);
  });

  it('buscar no pide nada al servidor', async () => {
    await abrirLista(servidor);
    const antes = servidor.pedidos.length;
    await escribir(BUSCAR, 'leche');
    await escribir(BUSCAR, 'leche gloria');
    await avanzar(1000);
    expect(servidor.pedidos).toHaveLength(antes);
  });

  const MUCHOS = productos(3000);

  it('con 3 000 productos dibuja 30 tarjetas o menos al abrir', async () => {
    guardarSesion();
    servidor.porPagina = 3000;
    servidor.productos = MUCHOS;
    await abrirApp();
    await irALaLista();
    await screen.findByText(MUCHOS[0]!.nombre);
    await avanzar(1000);
    const dibujadas = screen.queryAllByText(/^Producto inventado \d{4}$/).length;
    expect(dibujadas).toBeGreaterThan(0);
    expect(dibujadas).toBeLessThanOrEqual(30);
  });

  it('con 3 000 productos, los de más abajo también se encuentran', async () => {
    guardarSesion();
    servidor.porPagina = 3000;
    servidor.productos = MUCHOS;
    await abrirApp();
    await irALaLista();
    await screen.findByText(MUCHOS[0]!.nombre);
    await escribir(BUSCAR, 'inventado 2999');
    expect(await screen.findByText('Producto inventado 2999')).toBeOnTheScreen();
    expect(screen.queryAllByText(/^Producto inventado \d{4}$/)).toHaveLength(1);
  });
});

describe('CA-13 · lo que cambió otro celular', () => {
  const NUEVA = unProducto(9, { nombre: 'Leche nueva', precio: 520 });

  it('aparece en 30 segundos, sin borrar lo que se está buscando', async () => {
    await abrirLista(servidor);
    await escribir(BUSCAR, 'leche');
    servidor.otroCelular({ ...NUEVA });
    servidor.otroCelular({ id: GLORIA.id, precio: 480 });
    await avanzar(31_000);
    expect(await screen.findByText('Leche nueva')).toBeOnTheScreen();
    expect(screen.getByText('S/ 4.80')).toBeOnTheScreen();
    expect(screen.queryByText('S/ 4.50')).toBeNull();
    expect(await escrito(BUSCAR)).toBe('leche');
    expect(screen.queryByText(CAFE.nombre)).toBeNull();
  });

  it('aparece al volver a la app', async () => {
    await abrirLista(servidor);
    servidor.otroCelular({ ...NUEVA });
    await volverDelFondo(5);
    expect(await screen.findByText('Leche nueva')).toBeOnTheScreen();
  });
});

describe('CA-12 · sin internet', () => {
  it('con el catálogo guardado se ve la lista y lo dice', async () => {
    await abrirLista(servidor);
    await reabrirSinInternet(servidor);
    expect(await screen.findByText(TEXTO.notaSinInternet)).toBeOnTheScreen();
    expect(nombresALaVista()).toHaveLength(4);
    expect(screen.queryByText(MENSAJE.sinConexion)).toBeNull();
    expect(screen.queryByRole('button', { name: 'Probar de nuevo' })).toBeNull();
  });

  it('se busca y se abre un producto', async () => {
    await abrirLista(servidor);
    const app = await reabrirSinInternet(servidor);
    await escribir(BUSCAR, 'pina');
    await fireEvent.press(await tarjeta(PINA.nombre));
    await tocable('Editar producto');
    expect(app.getPathname()).toBe(`/producto/${PINA.id}`);
    expect(screen.getByText(PINA.nombre)).toBeOnTheScreen();
  });

  it('se escanea', async () => {
    await abrirLista(servidor);
    await reabrirSinInternet(servidor);
    await tocar('Escanear');
    await tocable('Escribir el número');
    expect(camaraEncendida()).toBe(true);
    await enfocar(GLORIA.codigo);
    expect(await tarjetaVerde(GLORIA.nombre)).toHaveTextContent(/S\/ 4\.50 · sin contar/);
  });

  it('la nota se va cuando vuelve internet', async () => {
    await abrirLista(servidor);
    await reabrirSinInternet(servidor);
    await screen.findByText(TEXTO.notaSinInternet);
    servidor.cortado = false;
    await avanzar(31_000);
    expect(screen.queryByText(TEXTO.algunaNotaSinInternet)).toBeNull();
    expect(screen.getByText(GLORIA.nombre)).toBeOnTheScreen();
  });

  it('sin catálogo ni internet: el aviso y «Probar de nuevo», que baja la lista', async () => {
    guardarSesion();
    servidor.productos = DE_LA_TABLA;
    servidor.cortado = true;
    await abrirApp();
    await irALaLista();
    expect(await screen.findByText(MENSAJE.sinConexion)).toBeOnTheScreen();
    expect(screen.queryByText(TEXTO.vacia)).toBeNull();
    expect(screen.queryByText(TEXTO.algunaNotaSinInternet)).toBeNull();
    expect(screen.queryByText(TEXTO.perdido)).toBeNull();
    servidor.cortado = false;
    await tocar('Probar de nuevo');
    expect(await screen.findByText(GLORIA.nombre)).toBeOnTheScreen();
    expect(screen.queryByText(MENSAJE.sinConexion)).toBeNull();
  });

  it('CA-15 · con el catálogo dañado lo explica, y «Probar de nuevo» lo baja otra vez', async () => {
    await abrirLista(servidor);
    await avanzar(100);
    await screen.unmount();
    await cerrarApp();
    const { ensuciarArchivo } =
      jest.requireActual<typeof import('./tests/catalogo')>('./tests/catalogo');
    ensuciarArchivo();
    servidor.cortado = true;
    await abrirApp();
    await irALaLista();
    expect(await screen.findByText(TEXTO.perdido)).toBeOnTheScreen();
    expect(screen.queryByText(TEXTO.vacia)).toBeNull();
    servidor.cortado = false;
    await tocar('Probar de nuevo');
    expect(await screen.findByText(GLORIA.nombre)).toBeOnTheScreen();
    expect(screen.queryByText(TEXTO.perdido)).toBeNull();
  });

  it('en la primera bajada dice que está bajando, no que está vacía', async () => {
    guardarSesion();
    servidor.responder('listar_productos', 'colgado');
    await abrirApp();
    expect(await screen.findByText(TEXTO.bajando)).toBeOnTheScreen();
    expect(screen.queryByText(TEXTO.vacia)).toBeNull();
    expect(screen.queryByText(TEXTO.sinResultados)).toBeNull();
  });
});

describe('La barra de abajo', () => {
  async function enElDetalle() {
    const app = await abrirLista(servidor);
    await fireEvent.press(await tarjeta(GLORIA.nombre));
    await tocable('Editar producto');
    return app;
  }

  it.each([
    ['la lista', () => abrirLista(servidor)],
    ['el detalle', enElDetalle],
  ])('en %s, «Escanear» abre el escáner y «Volver» regresa', async (_, abrir) => {
    const app = await abrir();
    const antes = app.getPathname();
    await tocar('Escanear');
    await tocable('Escribir el número');
    expect(app.getPathname()).toBe('/escanear');
    await tocar('Volver');
    await tocable('Escanear');
    expect(app.getPathname()).toBe(antes);
    expect(camaraEncendida()).toBe(false);
  });

  it.each([
    ['la lista', () => abrirLista(servidor)],
    ['el detalle', enElDetalle],
  ])('en %s, «Inicio» lleva a Inicio, donde «Ajustes» abre Ajustes', async (_, abrir) => {
    const app = await abrir();
    // 006: «Ajustes» ya no está en la barra.
    expect(screen.queryByRole('button', { name: 'Ajustes' })).toBeNull();
    await tocar('Inicio');
    await tocar('Ajustes');
    await tocable('Cambiar mi PIN');
    expect(app.getPathname()).toBe('/ajustes');
  });

  it('en el detalle, «Productos» vuelve a la lista', async () => {
    const app = await enElDetalle();
    await tocar('Productos');
    await tocable('Producto nuevo');
    expect(app.getPathname()).toBe('/productos');
  });

  it('en la lista, «Productos» deja la lista', async () => {
    const app = await abrirLista(servidor);
    await tocar('Productos');
    await avanzar(500);
    expect(app.getPathname()).toBe('/productos');
    expect(screen.getByText(GLORIA.nombre)).toBeOnTheScreen();
    expect(tarjetas(GLORIA.nombre)).toHaveLength(1);
  });
});
