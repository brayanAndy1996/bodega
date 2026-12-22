// CA-19 (spec 005): la lista (09c) y el escáner (03c) dicen el stock como la tabla «Cómo se
// dice» de valores.md, con los textos escritos en `tests/valores-stock.ts`.
import { screen, within } from 'expo-router/testing-library';
import { StyleSheet, type TextStyle } from 'react-native';

import { avanzar, prepararCelular, tocar } from '../acceso/tests/apoyo';
import { enfocar } from '../tests/expo-camera';
import { STOCKS } from '../tests/valores-stock';
import { unProducto } from './tests/datos';
import { abrirEscaner, abrirLista, reabrirSinInternet, tarjeta, tarjetaVerde, verdes } from './tests/pantallas';
import { GRIS, nombreLeido, PAN, parte, ROJO } from './tests/stock';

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

const colorDentro = (elemento: Parameters<typeof within>[0], texto: string) => {
  const { style } = within(elemento).getByText(texto).props;
  return (StyleSheet.flatten(style as TextStyle) as TextStyle | undefined)?.color;
};

const CASOS = STOCKS.map((f) => ({
  ...f,
  producto: unProducto(30, {
    nombre: 'Producto de la tabla',
    se_vende_por: f.forma,
    precio: f.forma === 'kilo' ? 350 : 30,
    stock: f.stock,
    contado: f.contado,
  }),
  caso: `${f.stock} por ${f.forma}, ${f.contado ? 'contado' : 'sin contar'}`,
}));

describe('CA-19 · 09c, la lista', () => {
  it.each(CASOS)('$caso se ve «$lista»', async ({ producto, lista, tono, forma }) => {
    await abrirLista(servidor, [producto]);
    const suya = await tarjeta(producto.nombre);
    expect(within(suya).getByText(lista)).toBeOnTheScreen();
    expect(within(suya).getByText(forma === 'kilo' ? 'S/ 3.50' : 'S/ 0.30')).toBeOnTheScreen();
    // El stock reemplaza a «Por unidad» y «Por kilo».
    expect(screen.queryByText(/^Por (unidad|kilo)$/)).toBeNull();
    // El lector de pantalla también lo oye, con el nombre y el precio.
    expect(nombreLeido(suya)).toContain(producto.nombre);
    expect(nombreLeido(suya)).toContain(lista);
    expect(nombreLeido(suya)).toContain(forma === 'kilo' ? 'S/ 3.50' : 'S/ 0.30');
    const color = colorDentro(suya, lista);
    if (tono === 'alerta') expect(color).toBe(ROJO);
    else expect(color).toBe(GRIS);
  });

  it('cambia sola cuando otro celular mueve el stock', async () => {
    await abrirLista(servidor, [PAN]);
    expect(await screen.findByText('Quedan 46')).toBeOnTheScreen();
    servidor.otroCelularCuenta(PAN.id, 0);
    await avanzar(31_000);
    expect(await screen.findByText('Agotado')).toBeOnTheScreen();
    expect(screen.queryByText('Quedan 46')).toBeNull();
  });

  it('sin internet se ve el stock guardado', async () => {
    await abrirLista(servidor, [PAN]);
    await reabrirSinInternet(servidor);
    expect(await screen.findByText('Quedan 46')).toBeOnTheScreen();
  });
});

describe('CA-19 · 03c, al escanear', () => {
  const POR_KILO = CASOS.filter((c) => c.forma === 'kilo');

  // 006: por kilo todavía no se vende: no hay tarjeta verde ni se dice su stock.
  it.each(POR_KILO)('$caso no entra: sin stock a la vista y con «Ver producto»', async ({ producto }) => {
    await abrirEscaner(servidor, [producto]);
    await enfocar(producto.codigo);
    await avanzar(300);
    expect(
      screen.getByText('Se vende por kilo. Todavía no se puede vender así desde la app.'),
    ).toBeOnTheScreen();
    expect(screen.getByRole('button', { name: 'Ver producto' })).toBeOnTheScreen();
    expect(screen.queryByText(/ · |registrar|agotado|sin contar/i)).toBeNull();
    expect(verdes(producto.nombre)).toEqual([]);
  });

  const POR_UNIDAD = CASOS.filter((c) => c.forma === 'unidad');

  it.each(POR_UNIDAD)('$caso dice «$escaner»', async ({ producto, escaner, forma }) => {
    await abrirEscaner(servidor, [producto]);
    await enfocar(producto.codigo);
    await avanzar(300);
    const precio = forma === 'kilo' ? 'S/ 3.50 el kilo' : 'S/ 0.30';
    const detalle = `${precio} · ${escaner}`;
    expect(await screen.findByText(detalle)).toBeOnTheScreen();
    expect(await tarjetaVerde(producto.nombre)).toHaveTextContent(parte(detalle));
    expect(screen.queryByText(/· por (unidad|kilo)/)).toBeNull();
  });

  it('sin internet dice el stock guardado', async () => {
    await abrirLista(servidor, [PAN]);
    await reabrirSinInternet(servidor);
    await tocar('Escanear');
    await enfocar(PAN.codigo);
    await avanzar(300);
    expect(await screen.findByText('S/ 0.30 · quedan 46')).toBeOnTheScreen();
  });
});
