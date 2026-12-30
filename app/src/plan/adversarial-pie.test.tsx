// Ataques al pie con fondo de «Producto nuevo» y «Editar producto» en «Solo ver» (spec 022, C2; docs/diseno 11h):
// se monta sobre lo que se desplaza, y no puede tapar ningún campo ni comerse la pantalla con la letra grande o el
// teclado puesto. Las alturas se calculan por lo bajo (`ventas/tests/alturas.ts`).
import { screen } from 'expo-router/testing-library';
import { Dimensions, StyleSheet } from 'react-native';
import type { TestInstance } from 'test-renderer';

import { prepararCelular } from '../acceso/tests/apoyo';
import { AL_DIA, VENCIDA } from '../acceso/tests/plan';
import { medidasDeSiempre, medirDe, saleElTeclado } from '../clientes/tests/pantallas';
import { cerrarApp } from '../productos/tests/catalogo';
import {
  conLetraGrande,
  desdeAbajo,
  tapadoPor,
  vaEnLoQueSeDesplaza,
} from '../ventas/tests/alturas';
import { boton, HOY, seLee } from '../ventas/tests/pantallas';
import { irA, LECHE, PAPA_3 } from '../ventas/tests/ventas';
import { abrir, abrirVencida, enterarse, T } from './tests/apoyo';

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
  conLetraGrande(1);
  medidasDeSiempre();
  await cerrarApp();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const LISTA = [LECHE, PAPA_3];
const todos = (que: (e: TestInstance) => boolean, e: TestInstance = screen.root!): TestInstance[] => [
  ...(que(e) ? [e] : []),
  ...e.children.flatMap((h) => (typeof h === 'string' ? [] : todos(que, h))),
];
const estiloDe = (e: TestInstance) =>
  (StyleSheet.flatten(e.props.style as never) ?? {}) as Record<string, unknown>;
/** Los campos y todo el texto que se desplaza, hasta el último renglón. */
const loQueSeDesplaza = () =>
  todos((e) => e.type === 'TextInput' || e.type === 'Text').filter(vaEnLoQueSeDesplaza);

async function comprobar() {
  const suyos = loQueSeDesplaza();
  expect(suyos.filter((e) => e.type === 'TextInput').length).toBeGreaterThanOrEqual(7);
  expect(suyos.map(tapadoPor).filter((puntos) => puntos > 0)).toEqual([]);
  // Arriba del pie queda a la vista por lo menos un campo con su rótulo.
  const { height } = Dimensions.get('window');
  const { hasta } = desdeAbajo(await boton('Guardar producto'));
  // La línea, su espacio y lo que hay hasta el borde redondo.
  return height - hasta;
}

const RUTAS = [
  ['Producto nuevo', '/producto/nuevo'],
  ['Editar producto', `/editar/${LECHE.id}`],
  ['Editar uno por kilo', `/editar/${PAPA_3.id}`],
] as const;

describe.each(RUTAS)('%s a 360 × 640', (_, ruta) => {
  beforeEach(() => medirDe(360, 640));

  it.each([
    [1, 0],
    [1, 280],
    [1.3, 0],
    [1.3, 280],
    [2, 0],
    [2, 280],
  ])('en «Solo ver», con la letra ×%d y un teclado de %i: nada queda tapado', async (letra, teclado) => {
    await abrirVencida(servidor, ruta, LISTA);
    await seLee(T.noSeAnota);
    conLetraGrande(letra);
    if (teclado) await saleElTeclado(teclado);
    // 100: la línea en un renglón o dos con letra doble, y sus espacios; lo demás alcanza para un campo.
    expect(await comprobar()).toBeGreaterThan(100 + 90);
  });

  it('si vence con el formulario abierto y el teclado puesto, tampoco; al activar queda como al abrirlo', async () => {
    await abrir(servidor, ruta, LISTA);
    const cajas = () => todos((e) => e.type === 'View').map(estiloDe);
    const antes = cajas();
    await saleElTeclado(280);
    servidor.vence(VENCIDA);
    await enterarse();
    await seLee(T.noSeAnota);
    await comprobar();
    medirDe(360, 640);
    servidor.activan(AL_DIA);
    await enterarse();
    expect(cajas()).toEqual(antes);
  });
});
