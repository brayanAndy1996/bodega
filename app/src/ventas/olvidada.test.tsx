// La venta a medias de hace rato, en las pantallas (spec 006, CA-33; valores.md, «Venta a medias
// de hace rato»).
import { screen } from 'expo-router/testing-library';
import { StyleSheet } from 'react-native';
import type { TestInstance } from 'test-renderer';

import {
  avanzar,
  cambiarEstado,
  nombresTocables,
  prepararCelular,
  tocable,
} from '../acceso/tests/apoyo';
import { camaraEncendida } from '../productos/tests/pantallas';
import { enfocar } from '../tests/expo-camera';
import { DE_HACE_RATO } from '../tests/valores-venta';
import {
  abrirInicio,
  BARRA,
  boton,
  botones,
  escanear,
  HOY,
  HUEVO,
  irACobrar,
  irAEscanear,
  irAVenta,
  leido,
  lineas,
  pulsar,
  reiniciar,
  seLee,
  VER_VENTA,
  vender,
  venta,
} from './tests/pantallas';
import { GASEOSA, irA, LECHE, TIENDA, TRES_HORAS } from './tests/ventas';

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

/** Leche y gaseosa: S/ 7.50. */
const DOS: Parameters<typeof vender> = [
  [LECHE, 1],
  [GASEOSA, 1],
];
const INTACTA = [
  [LECHE.nombre, 1],
  [GASEOSA.nombre, 1],
];
const PREGUNTA = 'Quedó una venta a medias de hoy, 10:42 a. m.: 2 productos, S/ 7.50.';
const SEGUIR = 'Seguir con esta venta';
const EMPEZAR = 'Empezar otra';

async function preguntando() {
  const app = await abrirInicio(servidor, [...TIENDA, HUEVO]);
  await vender(...DOS);
  await reiniciar(HOY + TRES_HORAS + 1000);
  return app;
}

/** La app se va y vuelve con la hora cambiada. */
async function volverMasTarde(hora: number) {
  await cambiarEstado('background');
  irA(hora);
  await cambiarEstado('active');
  await avanzar(500);
}

describe('CA-33 · en Inicio', () => {
  it.each(DE_HACE_RATO)('cambiada %s y ahora %s dice «%s»', async (cambio, ahora, cuando) => {
    await abrirInicio(servidor, TIENDA, Date.parse(cambio));
    await vender(...DOS);
    await reiniciar(Date.parse(ahora));
    await seLee(`Quedó una venta a medias ${cuando}: 2 productos, S/ 7.50.`);
  });

  it('solo la pregunta: sin buscar, sin cuadrícula ni «Ver venta»', async () => {
    await preguntando();
    await seLee(PREGUNTA);
    expect(nombresTocables().sort()).toEqual(
      ['Ajustes', 'Avisos', ...BARRA, SEGUIR, EMPEZAR].sort(),
    );
    expect(leido()).not.toMatch(/Sin código de barras|Última venta|Escanea o busca/);
  });

  it('a las 2 h 59 min no sale', async () => {
    await abrirInicio(servidor);
    await vender(...DOS);
    await reiniciar(HOY + TRES_HORAS - 60_000);
    await boton(VER_VENTA);
    expect(screen.queryByText(/venta a medias/)).toBeNull();
  });

  it('ninguno de los dos botones pesa más que el otro', async () => {
    await preguntando();
    const aspecto = (e: TestInstance): unknown => {
      // Los márgenes no le dan peso a un botón.
      const estilo = Object.entries(
        (StyleSheet.flatten(e.props.style as never) ?? {}) as Record<string, unknown>,
      ).filter(([clave]) => !clave.startsWith('margin'));
      return {
        tipo: e.type,
        estilo,
        colores: e.props.colors as unknown,
        hijos: e.children.flatMap((h) => (typeof h === 'string' ? [] : [aspecto(h)])),
      };
    };
    expect(aspecto(await boton(SEGUIR))).toEqual(aspecto(await boton(EMPEZAR)));
  });

  it('«Seguir con esta venta» deja las líneas igual y se queda en Inicio', async () => {
    const app = await preguntando();
    await pulsar(SEGUIR);
    expect(app.getPathname()).toBe('/inicio');
    expect(lineas()).toEqual(INTACTA);
    await boton(/^Ver venta · S\/\s7\.50$/);
    expect(screen.queryByText(PREGUNTA)).toBeNull();
  });

  it('«Empezar otra» la vacía y se queda en Inicio', async () => {
    const app = await preguntando();
    await pulsar(EMPEZAR);
    expect(app.getPathname()).toBe('/inicio');
    expect(lineas()).toEqual([]);
    expect(botones(VER_VENTA)).toEqual([]);
    expect(screen.queryByText(PREGUNTA)).toBeNull();
    await seLee('Sin código de barras');
  });

  it('cerrar la app no la evita ni la borra', async () => {
    await preguntando();
    await reiniciar(HOY + TRES_HORAS + 5000);
    await seLee(PREGUNTA);
    expect(lineas()).toEqual(INTACTA);
  });

  it('también al volver a la app, sin cerrarla', async () => {
    await abrirInicio(servidor);
    await vender(...DOS);
    await volverMasTarde(HOY + TRES_HORAS + 1000);
    await seLee(PREGUNTA);
  });
});

describe('CA-33 · en Escanear', () => {
  it('la pregunta sola, sin encender la cámara, y nada se agrega', async () => {
    await preguntando();
    await pulsar('Escanear');
    await seLee(PREGUNTA);
    expect(camaraEncendida()).toBe(false);
    await tocable(SEGUIR);
    await tocable(EMPEZAR);
    expect(nombresTocables()).not.toContain('Escribir el número');
    expect(botones(VER_VENTA)).toEqual([]);
    expect(leido()).not.toContain('En esta venta');
    await enfocar(LECHE.codigo);
    await avanzar(300);
    expect(lineas()).toEqual(INTACTA);
  });

  it('«Seguir» enciende la cámara y se sigue sumando', async () => {
    const app = await preguntando();
    await pulsar('Escanear');
    await pulsar(SEGUIR);
    expect(app.getPathname()).toBe('/escanear');
    expect(camaraEncendida()).toBe(true);
    await escanear(LECHE);
    expect(lineas()[0]).toEqual([LECHE.nombre, 2]);
  });

  it('«Empezar otra» enciende la cámara con la venta vacía', async () => {
    await preguntando();
    await pulsar('Escanear');
    await pulsar(EMPEZAR);
    expect(camaraEncendida()).toBe(true);
    await escanear(GASEOSA);
    expect(lineas()).toEqual([[GASEOSA.nombre, 1]]);
  });

  it('si pasan las horas con la cámara abierta y se vuelve a la app, pregunta', async () => {
    await abrirInicio(servidor);
    await vender(...DOS);
    await irAEscanear();
    await volverMasTarde(HOY + TRES_HORAS + 1000);
    await seLee(PREGUNTA);
    expect(camaraEncendida()).toBe(false);
  });

  it('sin volver a la app, leer una etiqueta no agrega: pregunta', async () => {
    await abrirInicio(servidor);
    await vender(...DOS);
    await irAEscanear();
    irA(HOY + TRES_HORAS + 1000);
    await enfocar(LECHE.codigo);
    await avanzar(500);
    expect(lineas()).toEqual(INTACTA);
    await seLee(PREGUNTA);
  });
});

describe('CA-33 · en Venta actual y Cobrar', () => {
  it.each([
    ['/venta', irAVenta],
    ['/cobrar', irACobrar],
  ])('volver a la app en %s lleva a Inicio, que pregunta', async (ruta, ir) => {
    const app = await abrirInicio(servidor);
    await vender(...DOS);
    await ir();
    expect(app.getPathname()).toBe(ruta);
    await volverMasTarde(HOY + TRES_HORAS + 1000);
    expect(app.getPathname()).toBe('/inicio');
    await seLee(PREGUNTA);
    expect(lineas()).toEqual(INTACTA);
    expect(venta().porEnviar).toEqual([]);
  });
});
