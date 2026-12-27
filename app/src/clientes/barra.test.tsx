// La barra con «Fiados» (spec 010, CA-32) y «Resumen» (015, CA-13; plan.md, «Pantallas», «Barra»;
// docs/diseno 14b y 16b).
import { StyleSheet } from 'react-native';
import type { TestInstance } from 'test-renderer';

import { prepararCelular, tocable } from '../acceso/tests/apoyo';
import { cerrarApp } from '../productos/tests/catalogo';
import { nombreLeido, teclaAtras } from '../productos/tests/stock';
import { abrirInicio, BARRA, boton, botones, HOY, marcada, pulsar } from '../ventas/tests/pantallas';
import { irA, TIENDA_POR_KILO } from '../ventas/tests/ventas';
import { CARMEN, CLIENTES } from './tests/clientes';
import { abrirEn, medidasDeSiempre } from './tests/pantallas';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  jest.useFakeTimers();
  irA(HOY);
  servidor = prepararCelular();
});
afterEach(async () => {
  medidasDeSiempre();
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const enLaBarra = () => BARRA.map((nombre) => botones(nombre).length);

/** Cuánto del ancho que sobra se lleva ese elemento. */
const reparte = (e: TestInstance) => {
  const estilo = (StyleSheet.flatten(e.props.style as never) ?? {}) as { flex?: number; flexGrow?: number };
  return estilo.flex ?? estilo.flexGrow ?? 0;
};

it('«Fiados» abre la lista de clientes y se dice elegida; «Inicio» regresa', async () => {
  const atras = teclaAtras();
  servidor.clientes = CLIENTES;
  const app = await abrirInicio(servidor, TIENDA_POR_KILO);
  expect(marcada(await boton('Fiados'))).toBe(false);
  await pulsar('Fiados');
  expect(app.getPathname()).toBe('/fiados');
  expect(marcada(await boton('Fiados'))).toBe(true);
  expect(marcada(await boton('Inicio'))).toBe(false);
  await pulsar('Inicio');
  expect(app.getPathname()).toBe('/inicio');
  await pulsar('Fiados');
  await atras();
  expect(app.getPathname()).toBe('/inicio');
});

it('va también en «Productos», y entre las dos se pasa con un toque', async () => {
  servidor.clientes = CLIENTES;
  const app = await abrirInicio(servidor, TIENDA_POR_KILO);
  await pulsar('Productos');
  await pulsar('Fiados');
  expect(app.getPathname()).toBe('/fiados');
  await pulsar('Productos');
  expect(app.getPathname()).toBe('/productos');
  await pulsar('Escanear');
  expect(app.getPathname()).toBe('/escanear');
});

it.each(['/inicio', '/productos', '/fiados', `/cuenta/${CARMEN.id}`, '/resumen'])(
  'en %s: «Inicio», «Productos», escanear, «Fiados» y «Resumen», con escanear al centro',
  async (ruta) => {
    await abrirEn(servidor, ruta);
    expect(enLaBarra()).toEqual([1, 1, 1, 1, 1]);
    const escanear = await tocable('Escanear');
    const hermanos = escanear.parent!.children.filter((h): h is TestInstance => typeof h !== 'string');
    const medio = hermanos.indexOf(escanear);
    const [antes, despues] = [hermanos.slice(0, medio), hermanos.slice(medio + 1)];
    const suma = (lado: TestInstance[]) => lado.map(reparte).reduce((a, b) => a + b, 0);
    // A cada lado de escanear sobra lo mismo: no se corre.
    expect(suma(antes)).toBeGreaterThan(0);
    expect(suma(despues)).toBe(suma(antes));
    const orden = hermanos.map(nombreLeido).filter((nombre) => BARRA.includes(nombre));
    expect(orden).toEqual(['Inicio', 'Productos', 'Escanear', 'Fiados', 'Resumen']);
  },
);

it.each(['/cliente/nuevo', `/cliente/${CARMEN.id}`])('en %s no va: se está escribiendo', async (ruta) => {
  await abrirEn(servidor, ruta);
  expect(enLaBarra()).toEqual([0, 0, 0, 0, 0]);
});
