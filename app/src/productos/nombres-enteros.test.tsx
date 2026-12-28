// Los nombres que se partían a media palabra (019, F2, por los hallazgos de la 017 y la 018): «Mantequilla»
// en la cuadrícula de «Inicio», y «Acondicionador» junto a un precio de cinco cifras. Cada texto está
// medido con el archivo de Poppins y su letra; el lugar que le toca lo calcula `tests/anchos.ts`.
import { screen, within } from 'expo-router/testing-library';
import { StyleSheet } from 'react-native';

import {
  avanzar,
  escribir,
  letrasChicas,
  prepararCelular,
} from '../acceso/tests/apoyo';
import { medidasDeSiempre, medirDe } from '../clientes/tests/pantallas';
import {
  abrirInicio,
  agregar,
  boton,
  escanear,
  irAEscanear,
  propio,
  vender,
} from '../ventas/tests/pantallas';
import { reparto } from './tests/anchos';
import { cerrarApp } from './tests/catalogo';
import { unProducto } from './tests/datos';
import { abrirLista, tarjeta } from './tests/pantallas';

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
afterEach(async () => {
  medidasDeSiempre();
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.restoreAllMocks();
});

const estiloDe = (e: { props: Record<string, unknown> }) =>
  (StyleSheet.flatten(e.props.style as never) ?? {}) as Record<string, number | undefined>;

describe('017 · «Mantequilla» entera en la cuadrícula de «Inicio»', () => {
  /** En Poppins de peso 500 y tamaño 14. */
  const MIDE = 83.9;

  it.each([
    [360, 640],
    [390, 844],
  ])('a %i de ancho: la columna le da su ancho, y las cuatro entran', async (ancho, alto) => {
    medirDe(ancho, alto);
    const nombres = ['Mantequilla', 'Huevo', 'Papa', 'Queso'];
    await abrirInicio(servidor, nombres.map((nombre, i) => propio(70 + i, nombre)));
    const celda = await boton(agregar('Mantequilla'));
    const nombre = within(celda).getByText('Mantequilla');
    expect(estiloDe(nombre).fontSize).toBe(14);
    expect(reparto({}).ancho(nombre)).toBeGreaterThanOrEqual(MIDE);

    // La fila entera: cuatro columnas, sus huecos y los márgenes no pasan de la pantalla.
    const fila = celda.parent!;
    let margenes = 0;
    for (let e = celda.parent; e; e = e.parent) {
      for (const estilo of [estiloDe(e), StyleSheet.flatten(e.props.contentContainerStyle as never) ?? {}]) {
        const { paddingHorizontal, padding, paddingLeft, paddingRight, marginHorizontal } =
          estilo as Record<string, number | undefined>;
        margenes +=
          (paddingLeft ?? paddingHorizontal ?? padding ?? 0) +
          (paddingRight ?? paddingHorizontal ?? padding ?? 0) +
          2 * (marginHorizontal ?? 0);
      }
    }
    const anchos = [];
    for (const uno of nombres) anchos.push(estiloDe(await boton(agregar(uno))).width!);
    expect(new Set(anchos).size).toBe(1);
    const { columnGap, gap = 0 } = estiloDe(fila);
    const ocupan = 4 * anchos[0]! + 3 * (columnGap ?? gap) + margenes;
    expect(columnGap ?? gap).toBeGreaterThanOrEqual(0);
    expect(ocupan).toBeLessThanOrEqual(ancho + 0.01);
    expect(letrasChicas()).toEqual([]);
  });
});

describe('018 · «Acondicionador» a S/ 99999.99, a 360 de ancho', () => {
  /** Peso 600: los nombres en 15 y los montos en 16. */
  const MEDIDOS = {
    Acondicionador: 122.3,
    Leche: 44.3,
    'S/ 99999.99': 95.6,
    'S/ 999999.90': 106.0,
    'S/ 4.50': 56.7,
  };
  const CARO = unProducto(1, { nombre: 'Acondicionador', precio: 9_999_999 });
  const BARATO = unProducto(2, { nombre: 'Leche', precio: 450 });
  const enteroEn = (donde: Awaited<ReturnType<typeof boton>>, monto: string) => {
    const { ancho, juntos } = reparto(MEDIDOS);
    const nombre = within(donde).getByText(CARO.nombre);
    const precio = within(donde).getByText(monto);
    expect(estiloDe(nombre).fontSize).toBe(15);
    expect(ancho(nombre)).toBeGreaterThanOrEqual(MEDIDOS.Acondicionador);
    expect(ancho(precio)).toBeGreaterThanOrEqual(MEDIDOS[monto as keyof typeof MEDIDOS]);
    return juntos(nombre, precio);
  };
  /** Uno corto sigue con su precio al lado. */
  const juntoEn = (donde: Awaited<ReturnType<typeof boton>>) => {
    const { juntos } = reparto(MEDIDOS);
    return juntos(within(donde).getByText('Leche'), within(donde).getByText('S/ 4.50'));
  };
  beforeEach(() => medirDe(360, 640));

  it('en «Productos» el precio baja de renglón, y uno corto queda al lado', async () => {
    await abrirLista(servidor, [CARO, BARATO]);
    expect(enteroEn(await tarjeta(CARO.nombre), 'S/ 99999.99')).toBe(false);
    expect(juntoEn(await tarjeta('Leche'))).toBe(true);
  });

  it('al buscar en «Inicio», donde además está el «+»', async () => {
    await abrirInicio(servidor, [CARO, BARATO]);
    await escribir('Buscar por nombre o código', 'c');
    await avanzar(300);
    expect(enteroEn(await boton(agregar(CARO.nombre)), 'S/ 99999.99')).toBe(false);
    expect(juntoEn(await boton(agregar('Leche')))).toBe(true);
  });

  it.each([
    [1, 'S/ 99999.99'],
    // El importe más alto que se cobra: S/ 999999.99.
    [10, 'S/ 999999.90'],
  ])('en «Escanear», «En esta venta», con %i: %s', async (cuantos, monto) => {
    await abrirInicio(servidor, [CARO, BARATO]);
    await vender([CARO, cuantos]);
    await irAEscanear();
    expect(screen.getByText('En esta venta')).toBeOnTheScreen();
    enteroEn(await boton(new RegExp(`^Acondicionador, ${cuantos} ×`)), monto);
    // Con 10 la venta ya no admite otro.
    if (cuantos > 1) return;
    await escanear(BARATO);
    expect(juntoEn(await boton(/^Leche, 1 ×/))).toBe(true);
  });
});
