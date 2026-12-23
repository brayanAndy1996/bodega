// La venta a medias por kilo, por monto y con «Otro monto» (spec 008, CA-18 a CA-22, CA-27 y
// CA-28; plan.md, «Contratos»; contrato/valores.md, «Topes», «Avisos» y «En el celular»). Sin
// pantallas: lo que `ventas.ts` guarda y contesta. Lo de las unidades sigue en
// `venta-actual.test.ts`; lo que se envía, en `kilo-envio.test.ts`.
import type { Producto } from '@mi-bodega/cliente';

import { prepararCelular, TOKEN } from '../acceso/tests/apoyo';
import { centimos } from '../calculo';
import { correr, SESION } from '../productos/tests/catalogo';
import { unProducto } from '../productos/tests/datos';
import { recibido } from '../tests/expo-sqlite';
import { textosGuardados } from './tests/archivos';
import { encender, type Proceso, reencender } from './tests/proceso';
import {
  AZAFRAN,
  CO_01_COMPLETO,
  comoSeGuardan,
  COMPRA,
  confirmada,
  efectivo,
  enVentas,
  GASEOSA,
  irA,
  LECHE,
  linea,
  llevar,
  PAN,
  PAPA_3,
  type Pedida,
  pesa,
  por,
  QUESO,
  terminar,
  TIENDA_POR_KILO,
  TRES_HORAS,
  YAPE,
} from './tests/ventas';

jest.mock('expo-secure-store', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo')
    .almacenSeguro,
);
jest.mock('expo-crypto', () =>
  jest.requireActual<typeof import('../acceso/tests/apoyo')>('../acceso/tests/apoyo').cripto,
);

let servidor: ReturnType<typeof prepararCelular>;
let app: Proceso;
beforeEach(async () => {
  jest.useFakeTimers();
  irA(Date.parse('2026-12-22T15:42:00Z'));
  servidor = prepararCelular();
  servidor.productos = TIENDA_POR_KILO;
  app = await encender();
});
afterEach(async () => {
  await correr();
  app.matar();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const ver = () => app.ventas.verVentas();
const lineas = () => ver().lineas;
const PAPA_POR_UNIDAD: Producto = { ...PAPA_3, se_vende_por: 'unidad', precio: 60, stock: 30 };
const PAPA_CARA: Producto = { ...PAPA_3, precio: 400, version: 90, edicion: 2 };

/** Lo que contestó `hacer`, y la venta sigue igual, también para React y tras cerrar la app. */
async function nadaCambia<T>(hacer: () => T): Promise<T> {
  const antes = ver();
  const contesto = hacer();
  expect(ver()).toBe(antes);
  app = await reencender(app);
  expect(lineas()).toEqual(antes.lineas);
  return contesto;
}

describe('CA-18 · agregar', () => {
  it('cada modo se guarda con el dato que dio la persona, en el orden en que entró', async () => {
    await llevar(app.ventas, ...COMPRA);
    expect(lineas()).toEqual([
      {
        clave: LECHE.id, modo: 'unidad', producto_id: LECHE.id,
        nombre: 'Leche Gloria 400 g', precio: 450, cantidad: 1,
      },
      {
        clave: 'pesada', modo: 'peso', producto_id: PAPA_3.id,
        nombre: 'Papa amarilla', precio: 350, gramos: 677,
      },
      {
        clave: 'por-soles', modo: 'monto', producto_id: PAPA_3.id,
        nombre: 'Papa amarilla', precio: 350, monto: 200,
      },
      { clave: 'otro', modo: 'otro', monto: 305 },
    ]);
    app = await reencender(app);
    expect(lineas()).toEqual(comoSeGuardan(...COMPRA));
  });

  it('se ve enseguida, sin esperar al disco, y avisa', () => {
    let avisos = 0;
    app.ventas.suscribirVentas(() => (avisos += 1));
    expect(app.ventas.guardarPesada('a', PAPA_3, pesa(677))).toBe('listo');
    expect(lineas()).toEqual(comoSeGuardan(['a', PAPA_3, pesa(677)]));
    expect(avisos).toBeGreaterThan(0);
    expect(app.ventas.guardarOtroMonto('b', centimos(200))).toBe('listo');
    expect(lineas()).toHaveLength(2);
  });

  it('dos pesadas iguales del mismo producto son dos líneas', async () => {
    const dos: Pedida[] = [['a', PAPA_3, pesa(150)], ['b', PAPA_3, pesa(150)]];
    await llevar(app.ventas, ...dos);
    expect(lineas()).toEqual(comoSeGuardan(...dos));
    app = await reencender(app);
    expect(lineas()).toEqual(comoSeGuardan(...dos));
  });

  it('dos «Otro monto» también, y la leche de siempre sigue siendo una sola línea', async () => {
    await llevar(app.ventas, [LECHE, 1], ['a', 200], ['b', 200], [LECHE, 2]);
    expect(lineas()).toEqual(comoSeGuardan([LECHE, 3], ['a', 200], ['b', 200]));
  });

  it.each<[string, () => unknown, Pedida]>([
    ['una pesada', () => app.ventas.guardarPesada('a', PAPA_3, pesa(677)), ['a', PAPA_3, pesa(677)]],
    ['«2 soles»', () => app.ventas.guardarPesada('a', PAPA_3, por(200)), ['a', PAPA_3, por(200)]],
    ['«Otro monto»', () => app.ventas.guardarOtroMonto('a', centimos(200)), ['a', 200]],
  ])('dos toques seguidos agregan una sola: %s', async (_, tocar, pedida) => {
    expect([tocar(), tocar()]).toEqual(['listo', 'listo']);
    expect(lineas()).toEqual(comoSeGuardan(pedida));
    app = await reencender(app);
    expect(lineas()).toEqual(comoSeGuardan(pedida));
  });

  it('dos toques con el precio cambiando entre los dos: una, con el que se vio', () => {
    app.ventas.guardarPesada('a', PAPA_3, pesa(677));
    expect(app.ventas.guardarPesada('a', PAPA_CARA, pesa(677))).toBe('listo');
    expect(lineas()).toEqual(comoSeGuardan(['a', PAPA_3, pesa(677)]));
  });

  it('la segunda pesada, con el precio de ahora: la primera conserva el suyo', async () => {
    await llevar(app.ventas, ['a', PAPA_3, pesa(677)], ['b', PAPA_CARA, pesa(677)]);
    expect(lineas()).toEqual(comoSeGuardan(['a', PAPA_3, pesa(677)], ['b', PAPA_CARA, pesa(677)]));
  });

  it('un producto por kilo tocado como los demás sigue contestando `por_kilo`', async () => {
    await llevar(app.ventas, ['a', PAPA_3, pesa(677)]);
    expect(await nadaCambia(() => app.ventas.agregar(PAPA_3))).toBe('por_kilo');
  });

  it('se puede vender lo que está en 0, bajo cero o sin contar', () => {
    expect(app.ventas.guardarPesada('a', { ...PAPA_3, stock: 0 }, pesa(500))).toBe('listo');
    expect(app.ventas.guardarPesada('b', { ...PAPA_3, stock: -500 }, por(200))).toBe('listo');
    expect(app.ventas.guardarPesada('c', { ...QUESO, contado: false }, pesa(9000))).toBe('listo');
  });
});

describe('CA-18 · cambiar y quitar', () => {
  const ANTES: Pedida[] = [
    ['uno', PAPA_3, pesa(150)],
    [LECHE, 2],
    ['dos', PAPA_3, pesa(150)],
    ['otro', 305],
    ['tres', PAPA_3, por(200)],
  ];
  beforeEach(() => llevar(app.ventas, ...ANTES));

  it.each<[string, Pedida]>([
    ['otro peso', ['uno', PAPA_3, pesa(677)]],
    ['de peso a monto', ['uno', PAPA_3, por(500)]],
    ['el mismo', ['uno', PAPA_3, pesa(150)]],
  ])('cambiar una pesada, %s: conserva su lugar y las demás no cambian', async (_, nueva) => {
    const [clave, producto, cuanto] = nueva as [string, Producto, ReturnType<typeof pesa>];
    expect(app.ventas.guardarPesada(clave, producto, cuanto)).toBe('listo');
    expect(lineas()).toEqual(comoSeGuardan(nueva, ...ANTES.slice(1)));
    app = await reencender(app);
    expect(lineas()).toEqual(comoSeGuardan(nueva, ...ANTES.slice(1)));
  });

  it('de monto a peso no deja rastro del monto', () => {
    expect(app.ventas.guardarPesada('tres', PAPA_3, pesa(300))).toBe('listo');
    expect(Object.keys(lineas()[4]!).sort()).toEqual([
      'clave', 'gramos', 'modo', 'nombre', 'precio', 'producto_id',
    ]);
    expect(lineas()).toEqual(comoSeGuardan(...ANTES.slice(0, 4), ['tres', PAPA_3, pesa(300)]));
  });

  it('cambiar «Otro monto»', () => {
    expect(app.ventas.guardarOtroMonto('otro', centimos(150))).toBe('listo');
    expect(lineas()).toEqual(comoSeGuardan(...ANTES.slice(0, 3), ['otro', 150], ANTES[4]!));
  });

  it.each<[string, Producto]>([
    ['subió de precio', PAPA_CARA],
    ['pasó a unidad', PAPA_POR_UNIDAD],
  ])('CA-18 y CA-21 · si el producto %s, cambiar el peso conserva el precio de la línea', (_, ahora) => {
    expect(app.ventas.guardarPesada('dos', ahora, pesa(1250))).toBe('listo');
    expect(lineas()).toEqual(
      comoSeGuardan(ANTES[0]!, ANTES[1]!, ['dos', PAPA_3, pesa(1250)], ANTES[3]!, ANTES[4]!),
    );
  });

  it.each([
    ['uno', 0],
    ['dos', 2],
    ['otro', 3],
    ['tres', 4],
    [LECHE.id, 1],
  ])('quitar «%s» deja las otras iguales y en su orden', async (clave, puesto) => {
    const quedan = comoSeGuardan(...ANTES.filter((_, i) => i !== puesto));
    app.ventas.quitarLinea(clave);
    expect(lineas()).toEqual(quedan);
    // Otro toque en el mismo tacho no se lleva a la siguiente.
    app.ventas.quitarLinea(clave);
    expect(lineas()).toEqual(quedan);
    app = await reencender(app);
    expect(lineas()).toEqual(quedan);
  });

  it('quitar la última deja la venta vacía, y la siguiente tiene otro identificador', async () => {
    const { id } = JSON.parse(textosGuardados('actual')[0]!) as { id: string };
    for (const { clave } of lineas()) app.ventas.quitarLinea(clave);
    expect(lineas()).toEqual([]);
    await correr();
    expect(textosGuardados('actual')).toEqual([]);
    await llevar(app.ventas, ['uno', PAPA_3, por(200)]);
    expect(await confirmada(app.ventas, YAPE)).not.toBe(id);
  });

  it('quitada una pesada, volver a agregar con su clave la pone al final, con el precio de ahora', () => {
    app.ventas.quitarLinea('uno');
    expect(app.ventas.guardarPesada('uno', PAPA_CARA, pesa(150))).toBe('listo');
    expect(lineas()).toEqual(comoSeGuardan(...ANTES.slice(1), ['uno', PAPA_CARA, pesa(150)]));
  });

  it('`cambiarCantidad` es solo de las unidades: no toca ni quita las pesadas', async () => {
    for (const cantidad of [3, 0]) {
      app.ventas.cambiarCantidad(PAPA_3.id, cantidad);
      expect(lineas()).toEqual(comoSeGuardan(...ANTES));
    }
    expect(app.ventas.cambiarCantidad(LECHE.id, 7)).toBe('listo');
    expect(lineas()).toEqual(comoSeGuardan(ANTES[0]!, [LECHE, 7], ...ANTES.slice(2)));
    expect(app.ventas.cambiarCantidad(LECHE.id, 0)).toBe('listo');
    expect(lineas()).toEqual(comoSeGuardan(ANTES[0]!, ...ANTES.slice(2)));
    await correr();
  });

  it('«Vaciar» quita todo, también del archivo', async () => {
    app.ventas.vaciar();
    expect(lineas()).toEqual([]);
    app = await reencender(app);
    expect(lineas()).toEqual([]);
    expect(enVentas()).not.toContain('Papa');
  });
});

/** Diez de S/ 99999.99 son S/ 999999.90: faltan 9 céntimos para el tope. */
const CASI_LLENA: Pedida[] = Array.from({ length: 10 }, (_, i) => [`t${i}`, 9_999_999]);

describe('CA-19 · fuera de tope no cambia nada', () => {
  it.each<[string, Producto, ReturnType<typeof pesa> | ReturnType<typeof por>, string]>([
    ['0 g', PAPA_3, pesa(0), 'en_cero'],
    ['1 g de papa, que saldría S/ 0.00', PAPA_3, pesa(1), 'en_cero'],
    ['S/ 0.00', PAPA_3, por(0), 'en_cero'],
    ['1 000 000 g', PAPA_3, pesa(1_000_000), 'tope_peso'],
    ['un monto que pasa de 999 999 g', { ...PAPA_3, precio: 1000 }, por(1_000_000), 'tope_peso'],
  ])('%s: `%4$s`', async (_, producto, cuanto, falla) => {
    await llevar(app.ventas, ['a', PAPA_3, pesa(677)], [LECHE, 1]);
    // Ni una línea nueva ni la que ya estaba.
    expect(await nadaCambia(() => app.ventas.guardarPesada('nueva', producto, cuanto))).toBe(falla);
  });

  it('al cambiar una línea tampoco: sigue la que había', async () => {
    await llevar(app.ventas, ['a', PAPA_3, pesa(677)], ['b', 305]);
    const cambiar = (cuanto: ReturnType<typeof pesa>) => () =>
      app.ventas.guardarPesada('a', PAPA_3, cuanto);
    expect(await nadaCambia(cambiar(pesa(1)))).toBe('en_cero');
    expect(await nadaCambia(cambiar(pesa(1_000_000)))).toBe('tope_peso');
    expect(await nadaCambia(() => app.ventas.guardarOtroMonto('b', centimos(0)))).toBe('en_cero');
  });

  it('«Otro monto» en S/ 0.00 no entra, y de más de S/ 99999.99 tampoco', async () => {
    const otro = (monto: number) => () => app.ventas.guardarOtroMonto('a', centimos(monto));
    expect(await nadaCambia(otro(0))).toBe('en_cero');
    // El contrato no dice con qué contesta: la pantalla avisa antes, al leer lo escrito.
    expect(await nadaCambia(otro(10_000_000))).not.toBe('listo');
    expect(otro(9_999_999)()).toBe('listo');
  });

  it('un monto por kilo de más de S/ 99999.99 tampoco entra', async () => {
    const mas = () => app.ventas.guardarPesada('a', AZAFRAN, por(10_000_000));
    expect(await nadaCambia(mas)).not.toBe('listo');
    expect(app.ventas.guardarPesada('a', AZAFRAN, por(9_999_999))).toBe('listo');
  });

  it('los topes justos entran', async () => {
    const justas: Pedida[] = [
      ['a', PAPA_3, pesa(2)],
      ['b', { ...PAPA_3, precio: 100 }, pesa(999_999)],
      ['c', { ...PAPA_3, precio: 1000 }, por(999_999)],
      ['d', AZAFRAN, por(1)],
      ['e', 1],
    ];
    await llevar(app.ventas, ...justas);
    expect(lineas()).toEqual(comoSeGuardan(...justas));
  });

  it('200 líneas, también si son del mismo producto; las que ya están se cambian', async () => {
    const llena = Array.from({ length: 199 }, (_, i): Pedida => [`p${i}`, PAPA_3, pesa(100 + i)]);
    await llevar(app.ventas, ...llena, [LECHE, 1]);
    expect(lineas()).toHaveLength(200);
    expect(await nadaCambia(() => app.ventas.guardarPesada('p200', PAPA_3, pesa(100)))).toBe(
      'tope_lineas',
    );
    expect(await nadaCambia(() => app.ventas.guardarOtroMonto('p200', centimos(100)))).toBe(
      'tope_lineas',
    );
    expect(await nadaCambia(() => app.ventas.agregar(PAN))).toBe('tope_lineas');
    expect(app.ventas.guardarPesada('p7', PAPA_3, por(200))).toBe('listo');
    expect(app.ventas.agregar(LECHE)).toBe('listo');
    expect(lineas()).toHaveLength(200);
    expect(lineas()[7]).toEqual(comoSeGuardan(['p7', PAPA_3, por(200)])[0]);
    app.ventas.quitarLinea('p0');
    expect(app.ventas.guardarOtroMonto('p200', centimos(100))).toBe('listo');
  });

  it('S/ 999999.99 justos sí, y un céntimo más no, con cualquier modo', async () => {
    await llevar(app.ventas, ...CASI_LLENA, ['nueve', 9]);
    const centimo = unProducto(52, { precio: 1 });
    expect(await nadaCambia(() => app.ventas.guardarOtroMonto('x', centimos(1)))).toBe('tope_total');
    expect(await nadaCambia(() => app.ventas.guardarPesada('x', PAPA_3, pesa(2)))).toBe('tope_total');
    expect(await nadaCambia(() => app.ventas.guardarPesada('x', PAPA_3, por(1)))).toBe('tope_total');
    expect(await nadaCambia(() => app.ventas.agregar(centimo))).toBe('tope_total');
    expect(await nadaCambia(() => app.ventas.guardarOtroMonto('nueve', centimos(10)))).toBe(
      'tope_total',
    );
    expect(app.ventas.guardarOtroMonto('nueve', centimos(7))).toBe('listo');
    // 2 g de papa son S/ 0.01.
    expect(app.ventas.guardarPesada('x', PAPA_3, pesa(2))).toBe('listo');
    expect(app.ventas.guardarPesada('y', PAPA_3, pesa(2))).toBe('listo');
    expect(app.ventas.guardarPesada('z', PAPA_3, pesa(2))).toBe('tope_total');
  });

  it('S/ 0.05 de papa se agrega; en efectivo quedaría en S/ 0.00 y no se confirma', async () => {
    await llevar(app.ventas, ['a', PAPA_3, por(5)]);
    expect(await terminar(app.ventas.confirmar(efectivo(100)))).toBe('fallo');
    expect(lineas()).toEqual(comoSeGuardan(['a', PAPA_3, por(5)]));
    await confirmada(app.ventas, YAPE);
    expect(servidor.ventas()).toMatchObject([{ total: 5, marcas: [] }]);
  });
});

describe('CA-21 · sube el precio del kilo con la venta abierta', () => {
  const DE_PAPA: Pedida[] = [
    ['a', PAPA_3, pesa(677)],
    ['q', QUESO, por(500)],
    ['b', PAPA_3, por(200)],
    [LECHE, 1],
    ['o', 305],
    ['c', PAPA_3, pesa(150)],
  ];

  it('nada cambia hasta tocar el aviso; entonces, todas las de ese producto', async () => {
    await llevar(app.ventas, ...DE_PAPA);
    servidor.otroCelular({ id: PAPA_3.id, precio: 400 });
    app = await reencender(app);
    expect(lineas()).toEqual(comoSeGuardan(...DE_PAPA));

    expect(app.ventas.usarPrecio(PAPA_CARA)).toBe('listo');
    const cambiadas = comoSeGuardan(
      ['a', PAPA_CARA, pesa(677)],
      ['q', QUESO, por(500)],
      ['b', PAPA_CARA, por(200)],
      [LECHE, 1],
      ['o', 305],
      ['c', PAPA_CARA, pesa(150)],
    );
    expect(lineas()).toEqual(cambiadas);
    app = await reencender(app);
    expect(lineas()).toEqual(cambiadas);

    // 2.71 + 5.00 + 2.00 + 4.50 + 3.05 + 0.60. Salen 677, 500 y 150 g de papa.
    await confirmada(app.ventas, YAPE);
    expect(servidor.ventas()).toMatchObject([{ total: 1786, marcas: [] }]);
    expect(servidor.producto(PAPA_3.id).stock).toBe(1673);
  });

  it('si no se toca, se cobra el de antes y el servidor lo marca', async () => {
    await llevar(app.ventas, ['a', PAPA_3, pesa(677)], ['b', PAPA_3, por(200)]);
    servidor.otroCelular({ id: PAPA_3.id, precio: 400 });
    await confirmada(app.ventas, YAPE);
    expect(servidor.ventas()).toMatchObject([{ total: 437, marcas: ['precio_distinto'] }]);
  });

  it.each<[string, Pedida[], number, string]>([
    ['una quedaría en S/ 0.00', [['a', PAPA_3, pesa(677)], ['b', PAPA_3, pesa(2)]], 200, 'en_cero'],
    ['una pasaría de 999 999 g', [['a', PAPA_3, pesa(677)], ['b', PAPA_3, por(10_000)]], 10, 'tope_peso'],
    [
      'la venta pasaría de S/ 999999.99',
      [...CASI_LLENA.slice(1), ['a', PAPA_3, pesa(999_999)]],
      10_100,
      'tope_total',
    ],
  ])('si %s, no cambia ninguna', async (_, pedidas, precio, falla) => {
    await llevar(app.ventas, ...pedidas);
    expect(await nadaCambia(() => app.ventas.usarPrecio({ ...PAPA_3, precio }))).toBe(falla);
  });
});

describe('CA-22 · el producto cambia de forma', () => {
  it('con la hoja abierta: no se agrega y se dice', async () => {
    await llevar(app.ventas, [LECHE, 1]);
    for (const cuanto of [pesa(677), por(200)]) {
      expect(
        await nadaCambia(() => app.ventas.guardarPesada('a', PAPA_POR_UNIDAD, cuanto)),
      ).toBe('por_unidad');
    }
  });

  it('de kilo a unidad: agregarlo otra vez hace una línea por unidad y no toca la pesada', async () => {
    await llevar(app.ventas, ['a', PAPA_3, pesa(677)]);
    expect(app.ventas.agregar(PAPA_POR_UNIDAD)).toBe('listo');
    expect(app.ventas.agregar(PAPA_POR_UNIDAD)).toBe('listo');
    const dos = [...comoSeGuardan(['a', PAPA_3, pesa(677)]), linea(PAPA_POR_UNIDAD, 2)];
    expect(lineas()).toEqual(dos);
    app = await reencender(app);
    expect(lineas()).toEqual(dos);
    app.ventas.quitarLinea('a');
    expect(lineas()).toEqual([linea(PAPA_POR_UNIDAD, 2)]);
  });

  it('de unidad a kilo: la pesada entra aparte, y quitar la de unidades la deja', async () => {
    const gaseosaPorKilo: Producto = { ...GASEOSA, se_vende_por: 'kilo', precio: 900 };
    await llevar(app.ventas, [GASEOSA, 2], ['a', gaseosaPorKilo, pesa(500)]);
    expect(lineas()).toEqual(comoSeGuardan([GASEOSA, 2], ['a', gaseosaPorKilo, pesa(500)]));
    app.ventas.quitarLinea(GASEOSA.id);
    expect(lineas()).toEqual(comoSeGuardan(['a', gaseosaPorKilo, pesa(500)]));
  });

  it('el precio de una forma nunca pasa a una línea de la otra', async () => {
    await llevar(app.ventas, ['a', PAPA_3, pesa(677)], [GASEOSA, 2]);
    app.ventas.usarPrecio(PAPA_POR_UNIDAD);
    expect(app.ventas.usarPrecio({ ...GASEOSA, se_vende_por: 'kilo', precio: 900 })).toBe('por_kilo');
    expect(lineas()).toEqual(comoSeGuardan(['a', PAPA_3, pesa(677)], [GASEOSA, 2]));

    // Con las dos formas a la vez, la de unidades sigue con el suyo.
    await llevar(app.ventas, [PAPA_POR_UNIDAD, 1]);
    app.ventas.usarPrecio(PAPA_CARA);
    expect(lineas()[2]).toEqual(linea(PAPA_POR_UNIDAD, 1));
    app.ventas.usarPrecio({ ...PAPA_POR_UNIDAD, precio: 70 });
    expect(lineas()[2]).toEqual(linea(PAPA_POR_UNIDAD, 1, 70));
    expect([350, 400]).toContain((lineas()[0] as { precio: number }).precio);
  });
});

describe('CA-27 · una venta a medias de hace 3 horas', () => {
  async function deHaceRato(): Promise<number> {
    await llevar(app.ventas, ['o', 305]);
    const desde = Date.now();
    expect(app.ventas.guardarPesada('a', PAPA_3, pesa(677))).toBe('listo');
    expect(app.ventas.guardarPesada('b', PAPA_3, por(200))).toBe('listo');
    return desde;
  }

  it('se cumplen con la hoja abierta: no se agrega, y sale la pregunta con las tres líneas', async () => {
    const desde = await deHaceRato();
    const antes = lineas();
    irA(desde + TRES_HORAS);
    // Nadie llamó a `revisarVenta`: la hoja estaba encima.
    expect(app.ventas.guardarPesada('c', PAPA_3, por(200))).toBe('olvidada');
    expect(app.ventas.guardarOtroMonto('d', centimos(200))).toBe('olvidada');
    // 3.05 + 2.37 + 2.00, y cada pesada cuenta como un producto.
    expect(ver()).toMatchObject({
      lineas: antes,
      olvidada: { desde, productos: 3, total: 742 },
    });
    expect(app.ventas.agregar(PAPA_3)).toBe('olvidada');

    app.ventas.seguirConLaVenta();
    expect(app.ventas.guardarPesada('c', PAPA_3, por(200))).toBe('listo');
    expect(lineas()).toEqual([...antes, ...comoSeGuardan(['c', PAPA_3, por(200)])]);
  });

  it('un segundo antes todavía entra, y tras «Empezar otra» también', async () => {
    const desde = await deHaceRato();
    irA(desde + TRES_HORAS - 1000);
    expect(app.ventas.guardarPesada('c', PAPA_3, por(200))).toBe('listo');
    irA(desde + 2 * TRES_HORAS);
    expect(app.ventas.guardarPesada('d', PAPA_3, por(200))).toBe('olvidada');
    app.ventas.vaciar();
    expect(app.ventas.guardarPesada('d', PAPA_3, por(200))).toBe('listo');
    expect(lineas()).toEqual(comoSeGuardan(['d', PAPA_3, por(200)]));
  });

  it.each<[string, () => unknown]>([
    ['agregar una pesada', () => app.ventas.guardarPesada('c', PAPA_3, pesa(150))],
    ['agregar «Otro monto»', () => app.ventas.guardarOtroMonto('c', centimos(150))],
    ['cambiar una pesada', () => app.ventas.guardarPesada('a', PAPA_3, pesa(150))],
    ['quitar una línea', () => app.ventas.quitarLinea('a')],
    ['usar otro precio', () => app.ventas.usarPrecio(PAPA_CARA)],
  ])('%s cuenta como un cambio', async (_, cambiar) => {
    const desde = await deHaceRato();
    irA(desde + TRES_HORAS - 1);
    cambiar();
    irA(desde + TRES_HORAS + 1000);
    app.ventas.revisarVenta();
    expect(ver().olvidada).toBeNull();
    irA(desde + 2 * TRES_HORAS - 1);
    app.ventas.revisarVenta();
    expect(ver().olvidada).toMatchObject({ desde: desde + TRES_HORAS - 1 });
  });
});

describe('sin sesión y sin haber leído el archivo', () => {
  it('sin sesión no se agrega nada, y nada lanza', async () => {
    app.ventas.cerrarVentas();
    expect(app.ventas.guardarPesada('a', PAPA_3, pesa(677))).toBe('olvidada');
    expect(app.ventas.guardarOtroMonto('b', centimos(200))).toBe('olvidada');
    expect(() => app.ventas.quitarLinea('a')).not.toThrow();
    expect(lineas()).toEqual([]);
    await correr();
  });

  it('lo agregado antes de leer se junta con lo guardado, sin mezclar pesadas', async () => {
    await llevar(app.ventas, ['a', PAPA_3, pesa(150)], [LECHE, 1]);
    app.ventas.cerrarVentas();
    void app.ventas.abrirVentas(SESION);
    expect(lineas()).toEqual([]);
    expect(app.ventas.guardarPesada('b', PAPA_3, pesa(150))).toBe('listo');
    expect(app.ventas.guardarOtroMonto('c', centimos(200))).toBe('listo');
    expect(app.ventas.agregar(LECHE)).toBe('listo');
    await correr();
    const todas = comoSeGuardan(
      ['a', PAPA_3, pesa(150)],
      [LECHE, 2],
      ['b', PAPA_3, pesa(150)],
      ['c', 200],
    );
    expect(lineas()).toEqual(todas);
    app = await reencender(app);
    expect(lineas()).toEqual(todas);
  });
});

describe('CA-28 · lo que queda en `ventas.db`', () => {
  const campos = (texto: string) =>
    (JSON.parse(texto) as { lineas: object[] }).lineas.map((l) => Object.keys(l).sort().join());
  const DE_CADA_MODO = [
    'cantidad,clave,modo,nombre,precio,producto_id',
    'clave,gramos,modo,nombre,precio,producto_id',
    'clave,modo,monto,nombre,precio,producto_id',
    'clave,modo,monto',
  ];

  it('solo los campos de su tabla, a medias y en la cola', async () => {
    servidor.cortado = true;
    await llevar(app.ventas, ...COMPRA);
    const [aMedias] = textosGuardados('actual');
    expect(campos(aMedias!)).toEqual(DE_CADA_MODO);
    expect(Object.keys(JSON.parse(aMedias!) as object).sort()).toEqual(['cambio', 'id', 'lineas']);
    await confirmada(app.ventas, YAPE);
    const [enCola] = textosGuardados('cola');
    expect(campos(enCola!)).toEqual(DE_CADA_MODO);
    expect(Object.keys(JSON.parse(enCola!) as object).sort()).toEqual([
      'hora', 'lineas', 'pago', 'total',
    ]);
    expect((JSON.parse(enCola!) as { lineas: object[] }).lineas).toEqual(comoSeGuardan(...COMPRA));
  });

  it('ni el importe de un peso, ni los gramos de un monto, ni costos', async () => {
    servidor.cortado = true;
    const delDueno = {
      ...PAPA_3,
      costo: { pagado: 87654, cantidad: 20000 },
      proveedor: 'Distribuidora Zafiro',
    };
    // 1 237 g son S/ 4.33, y S/ 12.34 son 3 526 g. A S/ 4.00: S/ 4.95 y 3 085 g.
    expect(app.ventas.guardarPesada('a', delDueno, pesa(1237))).toBe('listo');
    expect(app.ventas.guardarPesada('b', delDueno, por(1234))).toBe('listo');
    expect(app.ventas.guardarPesada('a', delDueno, pesa(1237))).toBe('listo');
    await correr();
    expect(app.ventas.usarPrecio({ ...delDueno, precio: 400 })).toBe('listo');
    await correr();
    await confirmada(app.ventas, YAPE);
    const todo = [...recibido, enVentas()].join('\n');
    expect(todo).toMatch(/gramos\\*":1237\b/);
    expect(todo).toMatch(/monto\\*":1234\b/);
    expect(todo).not.toMatch(/\b(433|495|3526|3085)\b/);
    expect(todo).not.toMatch(/importe|costo|pagado|proveedor|ganancia|87654|Zafiro/i);
    expect(todo).not.toContain(TOKEN);
  });
});

it('CA-28 · sin internet se arma y se confirma igual, y llega al volver', async () => {
  servidor.cortado = true;
  await llevar(app.ventas, ...CO_01_COMPLETO);
  const id = await confirmada(app.ventas, efectivo(2000));
  expect(ver()).toMatchObject({
    lineas: [],
    ultima: { total: 1700, vuelto: 300 },
    porEnviar: [{ id, lineas: comoSeGuardan(...CO_01_COMPLETO), total: 1700 }],
  });
  servidor.cortado = false;
  await terminar(app.ventas.enviarPendientes());
  expect(servidor.ventas()).toMatchObject([{ id, total: 1700, marcas: [] }]);
});

it('CA-2 · los importes que suma «Cobrar» salen de los cuatro modos', () => {
  const pedidas = comoSeGuardan(...COMPRA) as Parameters<typeof app.ventas.importesDe>[0];
  expect(app.ventas.importesDe(pedidas)).toEqual([450, 237, 200, 305]);
});
