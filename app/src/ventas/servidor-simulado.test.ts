// El servidor simulado con los cuatro modos (spec 008, CA-1 a CA-5, CA-7 y CA-8;
// contrato/valores.md, «Las cuatro líneas», «Topes» y «Al llegar»). Todas las pruebas de la app
// dependen de que calcule bien y por su cuenta: aquí se compara con los vectores y no se usa nada
// de `app/src/calculo`.
import { type DatosVenta, type Producto, vender } from '@mi-bodega/cliente';
import { readFileSync } from 'node:fs';
import path from 'node:path';

import { MENSAJE, prepararCelular, TOKEN, uuid } from '../acceso/tests/apoyo';
import { calcular, type LineaQueLlega } from '../acceso/tests/ventas';
import {
  AZAFRAN,
  CO_01_COMPLETO,
  comoViajan,
  efectivo,
  GASEOSA,
  LECHE,
  PAPA_3,
  type Pedida,
  pesa,
  por,
  QUESO,
  TIENDA_POR_KILO,
  YAPE,
} from './tests/ventas';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

const AHORA = Date.parse('2026-12-22T15:42:00Z');
const ID = uuid(123);

let servidor: ReturnType<typeof prepararCelular>;
beforeEach(() => {
  jest.useFakeTimers();
  jest.setSystemTime(AHORA);
  servidor = prepararCelular();
  servidor.productos = TIENDA_POR_KILO;
});
afterEach(() => {
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const datosDe = (lineas: LineaQueLlega[], total: number, pago = YAPE): DatosVenta => ({
  lineas,
  pago,
  total,
  hora: AHORA,
  reloj: AHORA,
});
const enviar = (datos: DatosVenta, id = ID) =>
  vender('http://servidor.prueba', TOKEN, id, datos);
const vende = (total: number, pago: typeof YAPE, ...pedidas: Pedida[]) =>
  enviar(datosDe(comoViajan(...pedidas), total, pago));
const stock = ({ id }: Producto) => servidor.producto(id).stock;

it('CA-1 · da lo mismo que los 212 vectores de `venta_mixta`', () => {
  const archivo = path.resolve(__dirname, '../../../vectores/calculo.json');
  const { casos } = JSON.parse(readFileSync(archivo, 'utf8')) as {
    casos: {
      id: string;
      regla: string;
      entrada: { medio: string; lineas: LineaQueLlega[] };
      esperado: { importes: number[]; gramos: (number | null)[]; redondeo: number; total: number };
    }[];
  };
  const mixtas = casos.filter((c) => c.regla === 'venta_mixta');
  expect(mixtas).toHaveLength(212);
  mixtas.forEach(({ id, entrada, esperado }, i) => {
    const salen = entrada.lineas.map(calcular);
    expect([id, salen.map((l) => l.importe)]).toEqual([id, esperado.importes]);
    expect([id, salen.map((l) => l.gramos)]).toEqual([id, esperado.gramos]);
    const lineas = entrada.lineas.map((l) =>
      l.modo === 'otro' ? l : { ...l, producto_id: l.modo === 'unidad' ? LECHE.id : PAPA_3.id },
    );
    const pago = entrada.medio === 'efectivo' ? efectivo(99_999_999) : YAPE;
    servidor.yaTenia(uuid(1000 + i), datosDe(lineas, esperado.total, pago));
    const { total, redondeo, marcas } = servidor.ventas().at(-1)!;
    expect([id, total, redondeo]).toEqual([id, esperado.total, esperado.redondeo]);
    expect(marcas).not.toContain('total_distinto');
  });
});

it('CA-2 · CO-01 completo: 1700, la papa con 571 g y S/ 2.00, y quedan 2 429 g', async () => {
  await expect(vende(1700, efectivo(2000), ...CO_01_COMPLETO)).resolves.toMatchObject({
    estado: 'listo',
    datos: { id: ID, total: 1700 },
  });
  const [venta] = servidor.ventas();
  expect(venta).toMatchObject({ total: 1700, redondeo: 0, marcas: [] });
  expect(venta!.lineas[2]).toEqual({
    modo: 'monto',
    producto_id: PAPA_3.id,
    nombre: 'Papa amarilla',
    cantidad: 571,
    precio: 350,
    importe: 200,
    movio: true,
  });
  expect([stock(LECHE), stock(PAPA_3)]).toEqual([23, 2429]);
  expect(servidor.violaciones).toEqual([]);
});

it.each<[string, number, typeof YAPE, Pedida[], Producto, number]>([
  ['CO-02 en efectivo', 230, efectivo(230), [['a', PAPA_3, pesa(677)]], PAPA_3, 2323],
  ['CO-02 con Yape', 237, YAPE, [['a', PAPA_3, pesa(677)]], PAPA_3, 2323],
  ['CO-03', 100, efectivo(100), [['a', PAPA_3, pesa(150)], ['b', PAPA_3, pesa(150)]], PAPA_3, 2700],
  ['CO-04', 500, efectivo(500), [['a', QUESO, por(500)]], QUESO, 2773],
  ['el azafrán', 10, efectivo(10), [['a', AZAFRAN, por(10)]], AZAFRAN, 99],
])('CA-3 y CA-7 · %s', async (_, total, pago, pedidas, producto, queda) => {
  await expect(vende(total, pago, ...pedidas)).resolves.toMatchObject({ datos: { total } });
  expect(servidor.ventas()).toMatchObject([{ total, marcas: [] }]);
  expect(stock(producto)).toBe(queda);
});

it('CA-5 · solo «Otro monto»: 300, sin productos ni movimientos', async () => {
  await expect(vende(300, efectivo(300), ['a', 305])).resolves.toMatchObject({
    estado: 'listo',
    datos: { total: 300, productos: [] },
  });
  expect(servidor.ventas()[0]!.lineas).toEqual([
    {
      modo: 'otro',
      producto_id: null,
      nombre: 'Otro monto',
      cantidad: null,
      precio: null,
      importe: 305,
      movio: false,
    },
  ]);
  expect(servidor.ventas()[0]!.marcas).toEqual([]);
  expect(servidor.movimientos()).toEqual([]);
});

it('CA-4 · repetir no mueve nada; los mismos números con otro modo dan 409', async () => {
  await vende(200, YAPE, ['a', PAPA_3, por(200)]);
  await expect(vende(200, YAPE, ['a', PAPA_3, por(200)])).resolves.toMatchObject({
    estado: 'listo',
  });
  await expect(vende(200, YAPE, ['a', PAPA_3, pesa(571)])).resolves.toMatchObject({
    codigo: 'venta_ya_guardada',
  });
  expect(servidor.ventas()).toHaveLength(1);
  expect(stock(PAPA_3)).toBe(2429);
});

describe('CA-7 · lo que no entra', () => {
  const papa = { producto_id: PAPA_3.id, precio: 350 };
  it.each<[string, LineaQueLlega]>([
    ['0 g', { modo: 'peso', ...papa, gramos: 0 }],
    ['−5 g', { modo: 'peso', ...papa, gramos: -5 }],
    ['1 000 000 g', { modo: 'peso', ...papa, gramos: 1_000_000 }],
    ['1 g de papa', { modo: 'peso', ...papa, gramos: 1 }],
    ['monto 0', { modo: 'monto', ...papa, monto: 0 }],
    ['monto −5', { modo: 'monto', ...papa, monto: -5 }],
    ['más de 999 999 g', { modo: 'monto', ...papa, precio: 1, monto: 1000 }],
    ['«Otro monto» de S/ 100 000.00', { modo: 'otro', monto: 10_000_000 }],
  ])('%s: 422', async (_, linea) => {
    await expect(enviar(datosDe([linea], 100))).resolves.toEqual({
      estado: 'rechazado',
      codigo: 'venta_invalida',
      mensaje: MENSAJE.ventaInvalida,
    });
    expect(servidor.ventas()).toEqual([]);
  });

  it.each<[string, object]>([
    ['un `otro` con producto', { modo: 'otro', monto: 300, producto_id: PAPA_3.id }],
    ['un `monto` con gramos', { modo: 'monto', ...papa, monto: 200, gramos: 571 }],
    ['gramos con decimales', { modo: 'peso', ...papa, gramos: 0.5 }],
    ['una línea sin modo', { ...papa, cantidad: 1 }],
    ['una clave del celular', { modo: 'otro', monto: 300, clave: 'a' }],
  ])('%s: 400, y queda como violación del contrato', async (_, linea) => {
    await expect(enviar(datosDe([linea as LineaQueLlega], 100))).resolves.toMatchObject({
      codigo: 'pedido_invalido',
    });
    expect(servidor.ventas()).toEqual([]);
    expect(servidor.violaciones).not.toEqual([]);
  });
});

it('CA-8 · la que va de otra forma se cobra, no mueve y marca; las demás sí mueven', async () => {
  servidor.otroCelular({ id: PAPA_3.id, se_vende_por: 'unidad', stock: 30, contado: true });
  servidor.otroCelular({ id: GASEOSA.id, se_vende_por: 'kilo', stock: 5000, contado: true });
  const total = 200 + 300 + 450 + 305;
  await vende(total, YAPE, ['a', PAPA_3, por(200)], [GASEOSA, 1], [LECHE, 1], ['b', 305]);
  expect(servidor.ventas()).toMatchObject([{ total, marcas: ['forma_cambiada'] }]);
  expect([stock(PAPA_3), stock(GASEOSA), stock(LECHE)]).toEqual([30, 5000, 23]);
});

it('`precio_distinto` compara el del kilo, también en `monto`', async () => {
  servidor.otroCelular({ id: PAPA_3.id, precio: 400 });
  await vende(200, YAPE, ['a', PAPA_3, por(200)]);
  expect(servidor.ventas()).toMatchObject([{ total: 200, marcas: ['precio_distinto'] }]);
});
