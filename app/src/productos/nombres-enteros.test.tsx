// Los nombres que se partían a media palabra (019, F2, por los hallazgos de la 017 y la 018): «Mantequilla»
// en la cuadrícula de «Inicio», y «Acondicionador» junto a un precio de cinco cifras. Cada texto está
// medido con el archivo de Poppins y su letra; el lugar que le toca lo calcula `tests/anchos.ts`. Se usa
// `medir`, que pone la letra en 1: la ventana de Jest la trae en 2.
import { screen, within } from 'expo-router/testing-library';
import { StyleSheet } from 'react-native';

import {
  avanzar,
  escribir,
  letrasChicas,
  prepararCelular,
} from '../acceso/tests/apoyo';
import { dejarDeMedir, medir } from '../acceso/tests/pantallas-celulares';
import { elMartes, vendidoDe } from '../acceso/tests/resumen';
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
  dejarDeMedir();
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
    medir(ancho, alto);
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

/**
 * En Poppins de peso 500 y tamaño 14: el nombre en un renglón y cada una de sus palabras. Con la letra
 * del celular más grande, todo crece igual.
 */
const MIDEN: Record<string, [entero: number, ...palabras: number[]]> = {
  Mantequilla: [83.9, 83.9],
  Huevo: [44.6, 44.6],
  'Bolsa chica': [81.1, 38.4, 39.1],
  'Galleta suelta': [98.3, 51.0, 43.6],
  'Jabón cortado': [104.4, 44.9, 55.8],
  'Pan francés': [83.7, 26.9, 53.1],
  'Papa amarilla': [99.9, 36.8, 59.5],
  'Queso fresco': [92.3, 45.1, 43.5],
  'Otro monto': [80.8, 30.5, 46.7],
  'Papel higiénico': [108.0, 39.6, 64.7],
  'Empanada pollo': [116.8, 78.4, 34.7],
  'Cancha salada': [109.2, 56.4, 49.1],
  'Shampoo sobre': [112.5, 68.9, 39.9],
};

describe('019, C2 · los nombres de la cuadrícula de «Inicio»', () => {
  /** El nombre como está en la cuadrícula y el ancho de su columna. */
  async function enSuColumna(nombre: string) {
    const celda = await boton(nombre === 'Otro monto' ? 'Agregar otro monto' : agregar(nombre));
    const cabe = reparto({}).ancho(within(celda).getByText(nombre));
    const [entero, ...palabras] = MIDEN[nombre]!;
    const enUno = entero <= cabe;
    return { columna: estiloDe(celda).width!, cabe, enUno, ocupa: enUno ? entero : Math.max(...palabras) };
  }

  it('a 360, «Mantequilla» entera y «Pan francés» en dos renglones: no se leen como uno', async () => {
    medir(360, 640);
    await abrirInicio(servidor, [propio(70, 'Mantequilla'), propio(71, 'Pan francés')]);
    const mantequilla = await enSuColumna('Mantequilla');
    const pan = await enSuColumna('Pan francés');
    expect([mantequilla.enUno, pan.enUno]).toEqual([true, false]);
  });

  it('a 360, entre dos nombres vecinos quedan 8 puntos o más', async () => {
    medir(360, 640);
    // En orden, como salen: cada uno con el de su lado.
    const nombres = [
      'Bolsa chica', 'Galleta suelta', 'Huevo', 'Jabón cortado',
      'Mantequilla', 'Pan francés', 'Papa amarilla', 'Queso fresco',
    ];
    await abrirInicio(servidor, nombres.map((nombre, i) => propio(70 + i, nombre)));
    const juntos: string[] = [];
    for (let i = 0; i < nombres.length - 1; i += 1) {
      if (i % 4 === 3) continue;
      const [uno, otro] = [await enSuColumna(nombres[i]!), await enSuColumna(nombres[i + 1]!)];
      const quedan = uno.columna - (uno.ocupa + otro.ocupa) / 2;
      if (quedan < 8) juntos.push(`${nombres[i]!} y ${nombres[i + 1]!}: ${quedan.toFixed(1)}`);
    }
    expect(juntos).toEqual([]);
  });

  it('a 390, los renglones del dibujo 02k', async () => {
    medir(390, 844);
    const EN_UNO = ['Bolsa chica', 'Huevo', 'Otro monto'];
    const EN_DOS = ['Galleta suelta', 'Jabón cortado', 'Pan francés', 'Papa amarilla', 'Queso fresco'];
    const nombres = [...EN_UNO.slice(0, 2), ...EN_DOS];
    await abrirInicio(servidor, nombres.map((nombre, i) => propio(70 + i, nombre)));
    const enUno: string[] = [];
    for (const nombre of [...EN_UNO, ...EN_DOS]) {
      if ((await enSuColumna(nombre)).enUno) enUno.push(nombre);
    }
    expect(enUno).toEqual(EN_UNO);
  });

  describe.each([
    [360, 640, 1],
    [390, 844, 1],
    [360, 640, 1.3],
    [390, 844, 1.3],
    [411, 891, 1.3],
  ])('a %i × %i, con la letra por %f', (ancho, alto, letra) => {
    it.each(Object.keys(MIDEN).filter((nombre) => nombre.includes(' ') && nombre !== 'Otro monto'))(
      'el tope no parte ninguna palabra de «%s»',
      async (nombre) => {
        medir(ancho, alto, letra);
        await abrirInicio(servidor, [propio(70, nombre)]);
        const { columna, cabe } = await enSuColumna(nombre);
        // La que no entra ni en la columna entera se parte igual: no es por el tope.
        const partidas = MIDEN[nombre]!.slice(1)
          .map((mide) => mide * letra)
          .filter((mide) => mide > cabe && mide <= columna);
        expect(partidas.map((mide) => `${mide.toFixed(1)} en ${cabe.toFixed(1)}`)).toEqual([]);
      },
    );
  });
});

describe('019, C2 · «Mantequilla» entera en «Lo más vendido»', () => {
  it.each([
    [360, 640],
    [390, 844],
  ])('a %i de ancho, y las tres tarjetas entran', async (ancho, alto) => {
    medir(ancho, alto);
    const TRES = ['Mantequilla', 'Leche', 'Queso'];
    const resumen = elMartes();
    resumen.resumen.de_7_dias.mas_vendidos = TRES.map((nombre, i) =>
      vendidoDe(80 + i, nombre, 900 - i, { unidades: 2 }),
    );
    servidor.resumen = resumen;
    // Con código de fábrica: no están en la cuadrícula.
    await abrirInicio(servidor, TRES.map((nombre, i) => unProducto(80 + i, { nombre })));
    await avanzar(500);
    const tarjetas = [];
    for (const nombre of TRES) tarjetas.push(await boton(agregar(nombre)));
    const nombre = within(tarjetas[0]!).getByText('Mantequilla');
    expect(estiloDe(nombre).fontSize).toBe(14);
    expect(reparto({}).ancho(nombre)).toBeGreaterThanOrEqual(MIDEN.Mantequilla![0]);
    const { gap = 0 } = estiloDe(tarjetas[0]!.parent!);
    const ocupan = tarjetas.reduce((suma, t) => suma + estiloDe(t).width!, 2 * gap);
    // Con los 20 de margen a cada lado.
    expect(ocupan).toBeLessThanOrEqual(ancho - 40 + 0.01);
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
  beforeEach(() => medir(360, 640));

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
