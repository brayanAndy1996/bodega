// «Venta actual» con lo que va por kilo (spec 008, CA-18, CA-20, CA-21 y CA-22; plan.md,
// «Pantallas»; valores.md, «Avisos» y «Sin stock»).
import type { Producto } from '@mi-bodega/cliente';
import { fireEvent, screen } from 'expo-router/testing-library';

import { avanzar, prepararCelular } from '../acceso/tests/apoyo';
import { AVISO_DE_HOJA, AVISO_DE_LINEA, AVISO_DE_STOCK_POR_KILO } from '../tests/valores-kilo';
import {
  AGREGAR,
  BODEGA_KILO,
  botonAtras,
  casilla,
  cerrarHoja,
  COBRAR_OTRO,
  escritoEn,
  estaMarcado,
  GUARDAR,
  guardar,
  hayHoja,
  hayOpcion,
  ladoMarcado,
  MONTO,
  OTRO_MONTO,
  PAPA_P,
  PESO,
  peso,
  porPeso,
  QUESO_P,
  soles,
  teclear,
  tocarFuera,
  veces,
} from './tests/hojas';
import {
  abrirInicio,
  agregar,
  boton,
  botones,
  confirmar,
  elegir,
  irAVenta,
  leido,
  lineas,
  pulsar,
  seLee,
  venderDeTodo,
  venta,
} from './tests/pantallas';
import { LECHE, pesa, type Pedida, por, sueltas } from './tests/ventas';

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

/** La del diseño 05c: S/ 4.50 + 7.00 + 4.38 + 1.50 = S/ 17.38. */
const LA_DEL_DISENO: Pedida[] = [
  [LECHE, 1],
  ['a', PAPA_P, pesa(2000)],
  ['b', PAPA_P, pesa(1250)],
  ['c', 150],
];

async function abrirVenta(que: Pedida[] = LA_DEL_DISENO, lista: Producto[] = BODEGA_KILO) {
  const app = await abrirInicio(servidor, lista);
  await venderDeTodo(...que);
  await irAVenta();
  return app;
}

const cobrar = () => boton('Cobrar');
const total = (monto: string) => seLee(`Total ${monto}`);
const CAMBIAR = (peso_: string, importe: string) =>
  new RegExp(`^Cambiar Papa amarilla, ${peso_}\\skg, S\\/\\s${importe}$`);
const QUITAR = /^Quitar Papa amarilla(,|$)/;
const CAMBIAR_OTRO = /^Cambiar Otro monto(,|$)/;
const QUITAR_OTRO = /^Quitar Otro monto(,|$)/;

describe('plan.md · las líneas por kilo y «Otro monto»', () => {
  it('cada una con su peso, el precio del kilo, su importe, «Cambiar» y «Quitar»', async () => {
    await abrirVenta();
    await seLee(
      LECHE.nombre,
      'S/ 4.50 c/u',
      '2 kg · S/ 3.50 el kilo',
      'S/ 7.00',
      '1.25 kg · S/ 3.50 el kilo',
      'S/ 4.38',
      'Otro monto',
      'Sin producto',
      'S/ 1.50',
    );
    await total('S/ 17.38');
    await boton(CAMBIAR('2', '7\\.00'));
    await boton(CAMBIAR('1\\.25', '4\\.38'));
    await boton(CAMBIAR_OTRO);
    expect(botones(QUITAR)).toHaveLength(2);
    await boton(QUITAR_OTRO);
    // Sin «− 1 +» en ellas.
    expect(botones(/^(Agregar uno de|Quitar uno de) (Papa|Otro)/)).toEqual([]);
    expect(screen.queryAllByLabelText(/^Cantidad de (Papa|Otro)/)).toEqual([]);
    const todo = leido();
    const orden = [LECHE.nombre, '2 kg ·', '1.25 kg ·', 'Sin producto'].map((t) => todo.indexOf(t));
    expect(orden).toEqual([...orden].sort((a, b) => a - b));
    expect(await cobrar()).toBeEnabled();
  });

  it('el lector distingue dos pesadas chicas', async () => {
    await abrirVenta([
      ['a', PAPA_P, pesa(150)],
      ['b', PAPA_P, por(200)],
    ]);
    await boton(CAMBIAR('0\\.15', '0\\.53'));
    await boton(CAMBIAR('0\\.571', '2\\.00'));
  });

  it('«Cobrar» y «Venta lista» cuentan líneas: dos pesadas son 2', async () => {
    await abrirVenta([
      ['a', PAPA_P, pesa(500)],
      ['b', PAPA_P, pesa(500)],
      ['c', 150],
      [LECHE, 3],
    ]);
    await pulsar('Cobrar');
    await confirmar();
    await seLee('4 productos');
    expect(servidor.ventas()).toMatchObject([{ total: 1850 }]);
  });
});

describe('CA-18 · cambiar o quitar una deja la otra igual', () => {
  it('quitar la primera pesada', async () => {
    await abrirVenta();
    await fireEvent.press(botones(QUITAR)[0]!);
    await avanzar(300);
    expect(lineas()).toEqual([
      [LECHE.nombre, 1],
      ['Papa amarilla', { gramos: 1250 }],
      ['Otro monto', { monto: 150 }],
    ]);
    await total('S/ 10.38');
  });

  it('quitar «Otro monto»', async () => {
    await abrirVenta();
    await pulsar(QUITAR_OTRO);
    expect(lineas()).toHaveLength(3);
    await total('S/ 15.88');
  });

  it('por peso: abre en «Por peso», con su dato, «Guardar cambio», y conserva lugar y precio', async () => {
    await abrirVenta();
    servidor.otroCelular({ id: PAPA_P.id, precio: 400 });
    await avanzar(31_000);
    await pulsar(CAMBIAR('1\\.25', '4\\.38'));
    await casilla(PESO);
    expect(await ladoMarcado()).toBe('peso');
    expect(await escritoEn(PESO)).toMatch(/^1\.250?$/);
    expect(await estaMarcado(peso('1 kilo'))).toBe(true);
    expect(await estaMarcado(peso('¼ kilo'))).toBe(true);
    // El precio es el de la línea, no el de ahora.
    await seLee('S/ 3.50 el kilo · ', '1 kilo y 250 gramos · S/ 4.38');
    expect(botones(AGREGAR)).toEqual([]);
    await boton(GUARDAR);
    await elegir(peso('½ kilo'));
    await guardar();
    expect(hayHoja()).toBe(0);
    expect(lineas()).toEqual([
      [LECHE.nombre, 1],
      ['Papa amarilla', { gramos: 2000 }],
      ['Papa amarilla', { gramos: 1500 }],
      ['Otro monto', { monto: 150 }],
    ]);
    expect(sueltas(venta().lineas).map((l) => l.precio)).toEqual([450, 350, 350, undefined]);
    await total('S/ 18.25');
  });

  it('por monto: abre en «Por monto» con sus soles', async () => {
    await abrirVenta([
      ['a', PAPA_P, pesa(500)],
      ['b', PAPA_P, por(200)],
    ]);
    await pulsar(CAMBIAR('0\\.571', '2\\.00'));
    await casilla(MONTO);
    expect(await ladoMarcado()).toBe('monto');
    expect(await escritoEn(MONTO)).toMatch(/^2(\.00)?$/);
    await seLee('Pesa 0.571 kg');
    await elegir(soles('S/ 3'));
    await guardar();
    expect(lineas()).toEqual([
      ['Papa amarilla', { gramos: 500 }],
      ['Papa amarilla', { monto: 300 }],
    ]);
  });

  it('al cambiar se puede pasar de monto a peso, en el mismo lugar', async () => {
    await abrirVenta([
      ['a', PAPA_P, por(200)],
      [LECHE, 1],
    ]);
    await pulsar(CAMBIAR('0\\.571', '2\\.00'));
    await porPeso();
    await teclear(PESO, '0.3');
    await guardar();
    expect(lineas()).toEqual([
      ['Papa amarilla', { gramos: 300 }],
      [LECHE.nombre, 1],
    ]);
  });

  it.each([
    [10_000, '10', '35\\.00', /^10(\.0*)?$/],
    [25_000, '25', '87\\.50', /^25(\.0*)?$/],
    [677, '0\\.677', '2\\.37', /^0\.677$/],
  ])('una de %i g: se guarda sin tocar nada y sigue igual, sin preguntar', async (g, kg, importe, dice) => {
    await abrirVenta([['a', PAPA_P, pesa(g)]]);
    await pulsar(CAMBIAR(kg, importe));
    expect(await escritoEn(PESO)).toMatch(dice);
    // Si la hoja muestra los dos botones, «kilos» ya está elegido.
    const kilos = /^\d+ kilos · S\/\s/;
    if (hayOpcion(kilos)) expect(await estaMarcado(kilos)).toBe(true);
    else expect(leido()).not.toContain('gramos o');
    await guardar();
    expect(leido()).not.toContain(AVISO_DE_HOJA.faltaElegir);
    expect(hayHoja()).toBe(0);
    expect(lineas()).toEqual([['Papa amarilla', { gramos: g }]]);
  });

  it('«Otro monto»: su hoja con lo que tenía', async () => {
    await abrirVenta();
    await pulsar(CAMBIAR_OTRO);
    expect(await escritoEn(COBRAR_OTRO)).toMatch(/^1\.50?$/);
    await boton(GUARDAR);
    await teclear(COBRAR_OTRO, '4');
    await guardar();
    expect(lineas().at(-1)).toEqual(['Otro monto', { monto: 400 }]);
    expect(lineas()).toHaveLength(4);
    await total('S/ 19.88');
  });

  it.each([
    ['la «X»', () => cerrarHoja()],
    ['tocar fuera', () => tocarFuera()],
  ])('%s al cambiar: la línea queda como estaba', async (_, cerrar) => {
    await abrirVenta();
    await pulsar(CAMBIAR('2', '7\\.00'));
    await elegir(peso('5 kilos'));
    await cerrar();
    expect(hayHoja()).toBe(0);
    expect(lineas()[1]).toEqual(['Papa amarilla', { gramos: 2000 }]);
    await total('S/ 17.38');
  });

  it('CA-28 · el botón de atrás cierra la hoja y se sigue en «Venta actual»', async () => {
    const atras = botonAtras();
    const app = await abrirVenta();
    await pulsar(CAMBIAR('2', '7\\.00'));
    await atras();
    expect(hayHoja()).toBe(0);
    expect(app.getPathname()).toBe('/venta');
    await total('S/ 17.38');
  });
});

describe('CA-20 · el aviso de stock por kilo', () => {
  const AVISO = 'La app dice que quedan 2.5 kg. Puedes venderlo igual.';

  it('sale una sola vez, bajo la última pesada de ese producto', async () => {
    await abrirVenta();
    await seLee(AVISO);
    expect(veces('Puedes venderlo igual')).toBe(1);
    const todo = leido();
    expect(todo.indexOf(AVISO)).toBeGreaterThan(todo.indexOf('1.25 kg ·'));
    expect(todo.indexOf(AVISO)).toBeLessThan(todo.indexOf('Sin producto'));
    expect(await cobrar()).toBeEnabled();
  });

  it('suma también lo pedido por monto, y con dos productos sale uno por cada uno', async () => {
    await abrirVenta([
      ['a', PAPA_P, por(700)],
      ['q', QUESO_P, pesa(3500)],
      ['b', PAPA_P, pesa(501)],
      ['r', QUESO_P, pesa(1)],
      ['o', 100],
    ]);
    await seLee(AVISO, 'La app dice que quedan 3 kg. Puedes venderlo igual.');
    expect(veces('Puedes venderlo igual')).toBe(2);
  });

  it.each(AVISO_DE_STOCK_POR_KILO)(
    'stock $stock (contado: $contado), pesadas $lleva: $aviso',
    async ({ stock, contado, lleva, aviso }) => {
      // A S/ 5.00 el kilo, hasta 1 g cobra un céntimo.
      const papa = { ...PAPA_P, precio: 500, stock, contado };
      await abrirVenta(
        lleva.map((g, i): Pedida => [`p${i}`, papa, pesa(g)]),
        [papa],
      );
      if (aviso) {
        await seLee(aviso);
        expect(veces('Puedes venderlo igual')).toBe(1);
      } else expect(leido()).not.toContain('Puedes venderlo igual');
    },
  );
});

describe('CA-21 · sube el precio del kilo', () => {
  const COMPRA: Pedida[] = [
    ['a', PAPA_P, pesa(677)],
    [LECHE, 1],
    ['b', PAPA_P, por(200)],
  ];

  async function conPrecio(precio: number, que = COMPRA) {
    await abrirVenta(que);
    servidor.otroCelular({ id: PAPA_P.id, precio });
    await avanzar(31_000);
  }

  it('nada cambia hasta tocar el aviso; entonces, todas las líneas de ese producto', async () => {
    await conPrecio(400);
    await seLee(AVISO_DE_LINEA.precioNuevo, '0.677 kg · S/ 3.50 el kilo');
    await total('S/ 8.87');
    const avisos = botones(/^Ahora cuesta S\/\s4\.00 el kilo\. Toca aquí para cambiarlo\.$/);
    expect(avisos.length).toBeGreaterThan(0);
    await fireEvent.press(avisos[0]!);
    await avanzar(300);
    await total('S/ 9.21');
    await seLee('0.677 kg · S/ 4.00 el kilo', 'S/ 2.71', '0.5 kg · S/ 4.00 el kilo', 'S/ 2.00');
    expect(leido()).not.toContain('Ahora cuesta');
    expect(sueltas(venta().lineas).map((l) => l.precio)).toEqual([400, 450, 400]);
  });

  it('si alguna quedaría en S/ 0.00, no cambia ninguna y sale su aviso', async () => {
    await conPrecio(100, [
      ['a', PAPA_P, pesa(677)],
      ['b', PAPA_P, pesa(2)],
    ]);
    await fireEvent.press(botones(/^Ahora cuesta/)[0]!);
    await avanzar(300);
    await seLee(AVISO_DE_HOJA.enCero);
    expect(sueltas(venta().lineas).map((l) => l.precio)).toEqual([350, 350]);
    await total('S/ 2.38');
  });
});

describe('CA-22 · el producto cambia de forma', () => {
  const junto = (nombre: string, forma: 'kilo' | 'unidad') =>
    `Para cobrar, quita ${nombre}: ahora se vende por ${forma}.`;

  it('a unidad: la línea lo dice, «Cobrar» se apaga y junto a él se dice qué quitar', async () => {
    const app = await abrirVenta([
      [LECHE, 1],
      ['a', PAPA_P, por(200)],
    ]);
    servidor.otroCelular({ id: PAPA_P.id, se_vende_por: 'unidad' });
    await avanzar(31_000);
    await seLee(AVISO_DE_LINEA.pasoAUnidad, junto('Papa amarilla', 'unidad'));
    expect(leido()).not.toContain('Ahora cuesta');
    expect(await cobrar()).toBeDisabled();
    await pulsar('Cobrar');
    expect(app.getPathname()).toBe('/venta');
    await pulsar(QUITAR);
    expect(await cobrar()).toBeEnabled();
    expect(leido()).not.toMatch(/Para cobrar, quita|Ahora se vende/);
    // Agregarlo otra vez usa la forma nueva: entra una unidad, sin hoja.
    await pulsar('Agregar otro producto');
    await pulsar(agregar('Papa amarilla'));
    expect(hayHoja()).toBe(0);
    expect(lineas()).toEqual([
      [LECHE.nombre, 1],
      ['Papa amarilla', 1],
    ]);
  });

  it('a kilo: lo mismo, y al agregarlo otra vez sale la hoja', async () => {
    const huevo = BODEGA_KILO.find((p) => p.nombre === 'Huevo')!;
    await abrirVenta([[huevo, 2]]);
    servidor.otroCelular({ id: huevo.id, se_vende_por: 'kilo' });
    await avanzar(31_000);
    await seLee(AVISO_DE_LINEA.pasoAKilo, junto('Huevo', 'kilo'));
    expect(await cobrar()).toBeDisabled();
    await pulsar('Quitar uno de Huevo');
    expect(await cobrar()).toBeDisabled();
    await pulsar('Quitar Huevo');
    await pulsar('Volver');
    await pulsar(agregar('Huevo'));
    await casilla(MONTO);
    expect(lineas()).toEqual([]);
  });

  it('una línea «Otro monto» no apaga «Cobrar»', async () => {
    await abrirVenta([['o', 100]]);
    servidor.otroCelular({ id: PAPA_P.id, se_vende_por: 'unidad' });
    await avanzar(31_000);
    expect(await cobrar()).toBeEnabled();
    expect(leido()).not.toContain('Ahora se vende');
    expect(botones(OTRO_MONTO)).toEqual([]);
  });
});
