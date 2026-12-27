// 10b Detalle (spec 004, CA-20 y CA-13): textos, barras de `vectores/codigos.json`, dibujo y el
// producto que no está guardado.
import { screen } from 'expo-router/testing-library';

import vectores from '../../../vectores/codigos.json';
import {
  avanzar,
  campo,
  guardarSesion,
  nombresTocables,
  prepararCelular,
  tocable,
  tocar,
  uuid,
} from '../acceso/tests/apoyo';
import { FRANCES, GLORIA, unProducto } from './tests/datos';
import {
  abrirDetalle,
  abrirEn,
  barrasDibujadas,
  dibujosALaVista,
  reabrirSinInternet,
  TEXTO,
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

const PAPA = unProducto(9, { nombre: 'Papa amarilla', se_vende_por: 'kilo', precio: 350 });

describe('CA-20 · el detalle', () => {
  it('por unidad: nombre, «Se vende por unidad» y precio', async () => {
    await abrirDetalle(servidor, GLORIA);
    expect(screen.getByText('Leche Gloria 400 g')).toBeOnTheScreen();
    expect(screen.getByText('Se vende por unidad')).toBeOnTheScreen();
    expect(screen.getByText(/S\/ 4\.50/)).toBeOnTheScreen();
    expect(screen.queryByText(/el kilo/)).toBeNull();
    expect(screen.queryByText(TEXTO.guardado)).toBeNull();
    expect(screen.queryByText(TEXTO.noEncontrado)).toBeNull();
  });

  it('por kilo: «Se vende por kilo» y el precio dice «el kilo»', async () => {
    await abrirDetalle(servidor, PAPA);
    // Sin costo (005): así «el kilo» es solo el del precio.
    await screen.findByText('Falta lo que te costó');
    expect(screen.getByText('Se vende por kilo')).toBeOnTheScreen();
    expect(screen.getByText(/S\/ 3\.50/)).toBeOnTheScreen();
    expect(screen.getByText(/el kilo/)).toBeOnTheScreen();
  });

  it.each(vectores.barras)('dibuja las barras de $codigo y escribe el número', async (v) => {
    await abrirDetalle(servidor, unProducto(1, { nombre: 'Inventado', codigo: v.codigo }));
    expect(barrasDibujadas()).toBe(v.barras);
    expect(screen.getByText(v.codigo)).toBeOnTheScreen();
    const propio = v.codigo.startsWith('2');
    expect(screen.queryByText('Código creado por la app') !== null).toBe(propio);
    expect(screen.queryByText('Código de fábrica') !== null).toBe(!propio);
  });

  it.each([
    [GLORIA, 'leche'],
    [FRANCES, 'baguette'],
    [PAPA, 'papa'],
    [unProducto(1, { nombre: 'Vela misionera' }), 'canasta'],
  ])('el dibujo grande sale del nombre (%#)', async (producto, dibujo) => {
    await abrirDetalle(servidor, producto);
    // Las hojas de adorno del diseño no cuentan.
    expect(dibujosALaVista().filter((d) => d !== 'hoja')).toEqual([dibujo]);
  });

  // Desde la 005 ya hay stock, costo y sus botones (`stock-detalle.test.tsx`).
  it('no tiene botones de lo que viene después', async () => {
    await abrirDetalle(servidor, GLORIA);
    await screen.findByText('Falta lo que te costó');
    // 018, CA-15: «Imprimir etiqueta» ya está.
    expect(screen.queryByText(/vencimiento|mínimo|historial/i)).toBeNull();
    const nombres = nombresTocables().map((n) =>
      n.includes('Falta lo que te costó') ? 'Falta lo que te costó' : n,
    );
    expect(nombres.sort()).toEqual(
      [
        'Inicio',
        'Contar',
        'Editar producto',
        'Escanear',
        'Falta lo que te costó',
        // 010, CA-32: la barra.
        'Fiados',
        // 018, CA-15.
        'Imprimir etiqueta',
        'Llegó más',
        'Productos',
        // 015, CA-13.
        'Resumen',
        'Volver',
      ].sort(),
    );
  });

  it('el lápiz abre la edición de ese producto', async () => {
    const app = await abrirDetalle(servidor, GLORIA);
    await tocar('Editar producto');
    await campo('Código de barras');
    expect(app.getPathname()).toBe(`/editar/${GLORIA.id}`);
  });

  it('«Volver» regresa a la lista', async () => {
    const app = await abrirDetalle(servidor, GLORIA);
    await tocar('Volver');
    await tocable('Producto nuevo');
    expect(app.getPathname()).toBe('/productos');
  });

  it('un identificador que no está guardado lo dice, y «Ver mis productos» va a la lista', async () => {
    guardarSesion();
    servidor.productos = [GLORIA];
    const app = await abrirEn(`/producto/${uuid(123456)}`);
    expect(await screen.findByText(TEXTO.noEncontrado)).toBeOnTheScreen();
    expect(screen.queryByRole('button', { name: 'Editar producto' })).toBeNull();
    await tocar('Ver mis productos');
    await screen.findByText(GLORIA.nombre);
    expect(app.getPathname()).toBe('/productos');
  });

  it('un enlace con el identificador de un producto guardado lo muestra, también sin internet', async () => {
    guardarSesion();
    servidor.productos = [GLORIA];
    await abrirEn(`/producto/${GLORIA.id}`);
    expect(await screen.findByText(GLORIA.nombre)).toBeOnTheScreen();
    await reabrirSinInternet(servidor);
    expect(await screen.findByText(GLORIA.nombre)).toBeOnTheScreen();
  });

  it('CA-13 · el precio que cambió otro celular aparece en 30 segundos', async () => {
    await abrirDetalle(servidor, GLORIA);
    servidor.otroCelular({ id: GLORIA.id, precio: 480 });
    await avanzar(31_000);
    expect(await screen.findByText(/S\/ 4\.80/)).toBeOnTheScreen();
    expect(screen.queryByText(/S\/ 4\.50/)).toBeNull();
  });
});
