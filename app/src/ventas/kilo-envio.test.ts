// Confirmar y enviar los cuatro modos (spec 008, CA-2 a CA-5, CA-24, CA-25 y CA-28;
// contrato/valores.md, «Las cuatro líneas» y «En el celular: `ventas.db`»). Sin pantallas. El
// servidor simulado calcula por su cuenta: si la app sumara otra cosa, la venta llegaría marcada
// `total_distinto`.
import type { DatosVenta, Pago, Producto } from '@mi-bodega/cliente';
import { readFileSync } from 'node:fs';
import path from 'node:path';

import { error, MENSAJE, prepararCelular } from '../acceso/tests/apoyo';
import { correr } from '../productos/tests/catalogo';
import { falla } from '../tests/expo-sqlite';
import {
  colaDe,
  type EnCola,
  escribirVentasDeLa006,
  idDeVenta,
  laEntiendeLa006,
  textosGuardados,
  ventaDeLa008,
  ventaGuardada,
} from './tests/archivos';
import { encender, type Proceso, reencender } from './tests/proceso';
import {
  AZAFRAN,
  CO_01_COMPLETO,
  comoSeGuardan,
  comoViajan,
  COMPRA,
  confirmada,
  efectivo,
  GASEOSA,
  irA,
  LECHE,
  llevar,
  PAPA_3,
  PAPA_TRAS_COMPRA,
  type Pedida,
  pesa,
  por,
  QUESO,
  terminar,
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

let servidor: ReturnType<typeof prepararCelular>;
let app: Proceso;
beforeEach(() => {
  jest.useFakeTimers();
  irA(AHORA);
  servidor = prepararCelular();
  servidor.productos = TIENDA_POR_KILO;
});
afterEach(async () => {
  falla.tras = null;
  await correr();
  app.matar();
  expect(servidor.violaciones).toEqual([]);
  jest.useRealTimers();
  jest.restoreAllMocks();
});

const ver = () => app.ventas.verVentas();
const stock = ({ id }: Producto) => servidor.producto(id).stock;
/** El cuerpo de cada envío de esa venta, sin `reloj`, que es el de cada intento. */
const cuerposDe = (id: string) =>
  servidor
    .de('vender')
    .filter((p) => p.ruta.endsWith(id))
    .map((p) => ({ ...p.cuerpo, reloj: 0 }));

describe('lo que viaja y lo que se cobra', () => {
  it.each<[string, Pedida[], Pago, number, [Producto, number][]]>([
    ['CA-2 · CO-01 completo', CO_01_COMPLETO, efectivo(2000), 1700, [[LECHE, 23], [PAPA_3, 2429]]],
    ['CA-3 · CO-02 en efectivo', [['a', PAPA_3, pesa(677)]], efectivo(230), 230, [[PAPA_3, 2323]]],
    ['CA-3 · CO-02 con Yape', [['a', PAPA_3, pesa(677)]], YAPE, 237, [[PAPA_3, 2323]]],
    [
      'CA-3 · CO-03: dos de 150 g',
      [['a', PAPA_3, pesa(150)], ['b', PAPA_3, pesa(150)]],
      efectivo(100),
      100,
      [[PAPA_3, 2700]],
    ],
    [
      'dos de 157 g cobran S/ 1.10, no S/ 1.00',
      [['a', PAPA_3, pesa(157)], ['b', PAPA_3, pesa(157)]],
      efectivo(200),
      110,
      [[PAPA_3, 2686]],
    ],
    ['CA-3 · CO-04', [['a', QUESO, por(500)]], efectivo(500), 500, [[QUESO, 2773]]],
    ['CA-5 · solo «Otro monto»', [['a', 305]], efectivo(300), 300, [[LECHE, 24], [PAPA_3, 3000]]],
    ['CA-7 · S/ 0.10 de azafrán', [['a', AZAFRAN, por(10)]], efectivo(10), 10, [[AZAFRAN, 99]]],
    ['los cuatro modos', COMPRA, efectivo(1200), 1190, [[LECHE, 23], [PAPA_3, PAPA_TRAS_COMPRA]]],
  ])('%s', async (_, pedidas, pago, total, quedan) => {
    app = await encender();
    await llevar(app.ventas, ...pedidas);
    const hora = Date.now();
    const id = await confirmada(app.ventas, pago);
    expect(servidor.de('vender')).toHaveLength(1);
    const { reloj, ...datos } = servidor.de('vender')[0]!.cuerpo as unknown as DatosVenta;
    // Ni la `clave`, ni los gramos de un monto, ni el importe de un peso.
    expect(datos).toStrictEqual({ lineas: comoViajan(...pedidas), pago, total, hora });
    expect(reloj).toBeGreaterThanOrEqual(hora);
    expect(servidor.ventas()).toMatchObject([{ id, total, marcas: [] }]);
    for (const [producto, queda] of quedan) {
      expect([producto.nombre, stock(producto)]).toEqual([producto.nombre, queda]);
    }
    expect(ver()).toMatchObject({ lineas: [], porEnviar: [], noAceptadas: [], ultima: { total } });
  });

  it('CA-1 · los 212 casos de `venta_mixta`, de la hoja al servidor: ninguno llega marcado', async () => {
    type Mixta = {
      id: string;
      regla: string;
      // Lo fiado tiene sus propios casos en la regla `venta` (010).
      entrada: { medio: Exclude<Pago['medio'], 'fiado'>; lineas: DatosVenta['lineas'] };
      esperado: { total: number };
    };
    const archivo = path.resolve(__dirname, '../../../vectores/calculo.json');
    const { casos } = JSON.parse(readFileSync(archivo, 'utf8')) as { casos: Mixta[] };
    const mixtas = casos.filter((c) => c.regla === 'venta_mixta');
    expect(mixtas).toHaveLength(212);
    app = await encender();
    for (const { id, entrada, esperado } of mixtas) {
      // Un producto para cada línea, con el precio del caso.
      const deLinea = (i: number, precio: number, se_vende_por: Producto['se_vende_por']) => ({
        ...PAPA_3,
        id: idDeVenta(100 + i),
        precio,
        se_vende_por,
      });
      const pedidas = entrada.lineas.map((l, i): Pedida => {
        if (l.modo === 'unidad') return [deLinea(i, l.precio, 'unidad'), l.cantidad];
        if (l.modo === 'otro') return [`l${i}`, l.monto];
        const cuanto = l.modo === 'peso' ? pesa(l.gramos) : por(l.monto);
        return [`l${i}`, deLinea(i, l.precio, 'kilo'), cuanto];
      });
      servidor.productos = pedidas.flatMap((p) =>
        p.length === 3 ? [p[1]] : typeof p[0] === 'string' ? [] : [p[0]],
      );
      await llevar(app.ventas, ...pedidas);
      const pago: Pago =
        entrada.medio === 'efectivo' ? efectivo(99_999_999) : { medio: entrada.medio };
      await confirmada(app.ventas, pago);
      const llego = servidor.ventas().at(-1)!;
      expect([id, llego.datos.total, llego.total, llego.marcas]).toEqual([
        id, esperado.total, esperado.total, [],
      ]);
    }
    expect(servidor.ventas()).toHaveLength(212);
  }, 60_000);

  it('CA-4 y CA-28 · sin señal se repite con el mismo cuerpo, y entra una vez', async () => {
    app = await encender();
    await llevar(app.ventas, ...COMPRA);
    servidor.responder('vender', 'sin_conexion', 'se_pierde');
    const id = await confirmada(app.ventas, YAPE);
    app = await reencender(app);
    await terminar(app.ventas.enviarPendientes());
    const [primero, ...demas] = cuerposDe(id);
    expect(demas).toHaveLength(2);
    for (const otro of demas) expect(otro).toStrictEqual(primero);
    expect(servidor.ventas()).toMatchObject([{ id, total: 1192, marcas: [] }]);
    expect(stock(PAPA_3)).toBe(PAPA_TRAS_COMPRA);
    expect(ver()).toMatchObject({ porEnviar: [], noAceptadas: [] });
  });

  it('una no aceptada se ve entera, y «Probar otra vez» la envía igual', async () => {
    servidor.responder('vender', error(422, 'venta_invalida', MENSAJE.ventaInvalida));
    app = await encender();
    await llevar(app.ventas, ...COMPRA);
    const id = await confirmada(app.ventas, YAPE);
    app = await reencender(app);
    expect(ver()).toMatchObject({
      porEnviar: [],
      noAceptadas: [{ id, total: 1192, anotada: false }],
    });
    expect(ver().noAceptadas[0]!.lineas).toEqual(comoSeGuardan(...COMPRA));
    expect(await terminar(app.ventas.probarOtraVez(id))).toBe('listo');
    const [antes, despues] = cuerposDe(id);
    expect(despues).toStrictEqual(antes);
    expect(servidor.ventas()).toMatchObject([{ id, marcas: [] }]);
  });

  it('CA-7 · 200 líneas de los cuatro modos caben en los 32 KB de la ruta', async () => {
    const caro = { ...PAPA_3, precio: 9_999_999 };
    const llena = Array.from({ length: 200 }, (_, i): Pedida => [`clave-${i}`, caro, por(100_000)]);
    app = await encender();
    await llevar(app.ventas, ...llena);
    await confirmada(app.ventas, YAPE);
    expect(servidor.ventas()).toMatchObject([{ total: 20_000_000 }]);
    expect(Buffer.byteLength(servidor.de('vender')[0]!.texto)).toBeLessThanOrEqual(20_930);
  });
});

describe('CA-24 · filas de esta app y de otras', () => {
  it('la de la 006 no entiende lo que va por kilo u «Otro monto», y sí lo de siempre', async () => {
    servidor.cortado = true;
    app = await encender();
    const ventas: [Pedida[], boolean][] = [
      [[[LECHE, 1], [GASEOSA, 3]], true],
      [[[LECHE, 1], ['a', PAPA_3, por(200)]], false],
      [[['a', PAPA_3, pesa(571)]], false],
      [[['a', 305]], false],
    ];
    for (const [pedidas, entiende] of ventas) {
      await llevar(app.ventas, ...pedidas);
      expect(textosGuardados('actual').map(laEntiendeLa006)).toEqual([entiende]);
      await confirmada(app.ventas, YAPE);
      expect(textosGuardados('actual')).toEqual([]);
      expect(laEntiendeLa006(textosGuardados('cola').at(-1)!)).toBe(entiende);
    }
  });

  it('lee sus propias filas, escritas antes de cerrarse', async () => {
    const guardada = ventaDeLa008(1, 1192, COMPRA);
    escribirVentasDeLa006({ cola: [guardada] });
    servidor.cortado = true;
    app = await encender();
    expect(ver().ilegible).toBe(false);
    expect(ver().porEnviar).toMatchObject([{ id: guardada.id, total: 1192 }]);
    expect(ver().porEnviar[0]!.lineas).toEqual(comoSeGuardan(...COMPRA));
    servidor.cortado = false;
    await terminar(app.ventas.enviarPendientes());
    expect(servidor.ventas()).toMatchObject([{ id: guardada.id, marcas: [] }]);
  });

  const [papa] = comoSeGuardan(['a', PAPA_3, pesa(677)]) as Record<string, unknown>[];
  const [soles] = comoSeGuardan(['a', PAPA_3, por(200)]) as Record<string, unknown>[];
  const [leche] = comoSeGuardan([LECHE, 1]) as Record<string, unknown>[];
  it.each<[string, unknown]>([
    ['un modo que no se conoce', { ...papa, modo: 'docena', cantidad: 1 }],
    ['un peso sin gramos', { ...papa, gramos: undefined }],
    ['un peso con los gramos en `cantidad`', { ...papa, gramos: undefined, cantidad: 677 }],
    ['gramos con decimales', { ...papa, gramos: 0.677 }],
    ['un monto sin monto', { ...soles, monto: undefined }],
    ['un monto sin precio', { ...soles, precio: undefined }],
    ['un monto sin producto', { ...soles, producto_id: undefined }],
    ['«Otro monto» sin monto', { clave: 'a', modo: 'otro' }],
    ['una pesada sin clave', { ...papa, clave: undefined }],
    ['una de unidad sin cantidad', { ...leche, cantidad: undefined }],
    ['algo que no es una línea', null],
  ])('%s: la fila se queda, se avisa y no frena a las demás', async (_, mala) => {
    const rara: EnCola = { ...ventaGuardada(1, 200, []), lineas: [leche!, mala as object] };
    const buena = ventaDeLa008(2, 1192, COMPRA);
    escribirVentasDeLa006({ cola: [rara, buena] });
    const antes = textosGuardados('cola')[0];
    app = await encender();
    expect(servidor.enviadas()).toEqual([buena.id]);
    expect(ver()).toMatchObject({ porEnviar: [], noAceptadas: [], ilegible: true });
    expect(textosGuardados('cola')).toEqual([antes]);
    app = await reencender(app);
    expect(ver().ilegible).toBe(true);
    expect(servidor.enviadas()).toEqual([buena.id]);
    expect(textosGuardados('cola')).toEqual([antes]);
  });

  it('una venta a medias que no se entiende no deja sin vender', async () => {
    escribirVentasDeLa006({
      actual: { id: idDeVenta(1), lineas: [{ ...papa, modo: 'docena' }], cambio: AHORA },
      cola: colaDe(1, GASEOSA, AHORA),
    });
    app = await encender();
    expect(ver().lineas).toEqual([]);
    expect(servidor.ventas()).toHaveLength(1);
    await llevar(app.ventas, ...COMPRA);
    await confirmada(app.ventas, YAPE);
    expect(servidor.ventas()).toHaveLength(2);
  });
});

/** Más operaciones de disco de las que hace cualquiera de estos recorridos: lo dice cada grupo. */
const PASOS = 45;
const pasos = Array.from({ length: PASOS }, (_, i) => i);

/** `COMPRA` en efectivo llegó una sola vez y el celular ya no la tiene. */
function llegoUnaVez() {
  expect(servidor.ventas()).toMatchObject([{ total: 1190, marcas: [] }]);
  expect(servidor.ventas()[0]!.datos.lineas).toEqual(comoViajan(...COMPRA));
  expect([stock(LECHE), stock(PAPA_3)]).toEqual([23, PAPA_TRAS_COMPRA]);
  expect(ver()).toMatchObject({
    lineas: [],
    ultima: { total: 1190, vuelto: 10 },
    porEnviar: [],
    noAceptadas: [],
    ilegible: false,
  });
}

describe('CA-25 · la app muere al confirmar una venta de los cuatro modos', () => {
  async function morir(operaciones: number, respuesta: 'normal' | 'se_pierde' | 'sin_conexion') {
    app = await encender();
    await llevar(app.ventas, ...COMPRA);
    servidor.responder('vender', respuesta);
    falla.tras = operaciones;
    const resultado = await terminar(app.ventas.confirmar(efectivo(1200)));
    await correr();
    app.matar();
    const sobraron = falla.tras;
    falla.tras = null;
    return { resultado, sobraron };
  }

  describe.each(['normal', 'se_pierde', 'sin_conexion'] as const)('respuesta: %s', (respuesta) => {
    it.each(pasos)('tras %i operaciones', async (operaciones) => {
      const { resultado, sobraron } = await morir(operaciones, respuesta);
      servidor.cortado = true;
      app = await encender();
      const { lineas, porEnviar, ilegible } = ver();
      const llegaron = servidor.ventas().map((v) => v.id);
      expect(ilegible).toBe(false);
      servidor.cortado = false;
      if (lineas.length > 0) {
        // A medias: entera, en ningún otro lado, y nunca se dijo que estaba guardada.
        expect(lineas).toEqual(comoSeGuardan(...COMPRA));
        expect({ porEnviar, llegaron }).toEqual({ porEnviar: [], llegaron: [] });
        expect(typeof resultado).not.toBe('object');
        await confirmada(app.ventas, efectivo(1200));
      } else {
        expect(porEnviar.length + llegaron.length).toBeGreaterThan(0);
        for (const venta of porEnviar) expect(venta.lineas).toEqual(comoSeGuardan(...COMPRA));
        await terminar(app.ventas.enviarPendientes());
      }
      await terminar(app.ventas.enviarPendientes());
      llegoUnaVez();
      if (operaciones === PASOS - 1) {
        // Con todas las operaciones llegó a terminar: no faltan puntos donde morir.
        expect(typeof resultado).toBe('object');
        expect(sobraron).toBeGreaterThan(0);
      }
    });
  });
});

describe('CA-25 · la app muere al agregar, cambiar y quitar', () => {
  /** La venta después de cada toque. */
  const POR_TOQUE: Pedida[][] = [
    [],
    [['a', PAPA_3, pesa(677)]],
    [['a', PAPA_3, pesa(677)], ['b', PAPA_3, por(200)]],
    [['a', PAPA_3, pesa(677)], ['b', PAPA_3, por(200)], ['c', 305]],
    [['a', PAPA_3, pesa(150)], ['b', PAPA_3, por(200)], ['c', 305]],
    [['a', PAPA_3, pesa(150)], ['c', 305]],
  ];
  async function morir(operaciones: number) {
    falla.tras = operaciones;
    app = await encender();
    await llevar(app.ventas, ['a', PAPA_3, pesa(677)]);
    await llevar(app.ventas, ['b', PAPA_3, por(200)]);
    await llevar(app.ventas, ['c', 305]);
    await llevar(app.ventas, ['a', PAPA_3, pesa(150)]);
    app.ventas.quitarLinea('b');
    await correr();
    app.matar();
    const sobraron = falla.tras;
    falla.tras = null;
    return sobraron;
  }

  it.each(pasos)('tras %i operaciones: queda la venta hasta algún toque', async (operaciones) => {
    const sobraron = await morir(operaciones);
    app = await encender();
    const { lineas, ilegible } = ver();
    expect(ilegible).toBe(false);
    expect(POR_TOQUE.map((pedidas) => comoSeGuardan(...pedidas))).toContainEqual(lineas);
    if (operaciones === PASOS - 1) {
      expect(sobraron).toBeGreaterThan(0);
      expect(lineas).toEqual(comoSeGuardan(...POR_TOQUE.at(-1)!));
    }
  });
});
